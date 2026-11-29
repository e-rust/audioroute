//! Sincronismo pelo microfone: cada saÃ­da toca o sinal de teste do motor
//! ([`audioroute_core::engine::probe`]) e um microfone deste computador grava. O tempo entre
//! entregar o sinal Ã  saÃ­da e ele chegar ao microfone Ã© a latÃªncia dela (driver, rede, caixa e
//! ar); somada Ã  latÃªncia dos cabos atÃ© ela, dÃ¡ quanto cada saÃ­da estÃ¡ atrÃ¡s das outras. O
//! atraso de sincronizaÃ§Ã£o de cada uma completa a diferenÃ§a para a mais lenta.
//!
//! O sinal entra no motor, na saÃ­da: o caminho medido Ã© o mesmo do som de verdade, inclusive
//! a rede atÃ© um participante. SÃ³ o microfone Ã© aberto Ã  parte, em modo compartilhado.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use audioroute_core::config::MAX_DELAY_MS;
use audioroute_core::audio::{CHANNELS, SAMPLE_RATE};
use audioroute_core::engine::probe;
use audioroute_core::{StreamOpener, StreamRequest};
use uuid::Uuid;

use crate::backend;

/// Quantas vezes cada saÃ­da toca o sinal (vale a mediana).
const REPEATS: usize = 4;
/// Intervalo entre dois sinais.
const SPACING: Duration = Duration::from_millis(1000);
/// AtÃ© quanto depois de tocar o sinal pode chegar ao microfone.
const WINDOW: Duration = Duration::from_millis(900);
/// Folga antes do instante de tocar, na busca (o relÃ³gio do microfone Ã© estimado).
const EARLY: Duration = Duration::from_millis(20);
/// ConfianÃ§a mÃ­nima de um achado (ver [`probe::find`]).
const MIN_CONFIDENCE: f32 = 8.0;
/// Quantos achados por saÃ­da para valer a medida.
const MIN_HITS: usize = 2;

/// Um dispositivo que pode entrar na mediÃ§Ã£o.
#[derive(Clone, Debug)]
pub struct Choice {
    pub id: String,
    pub name: String,
}

/// O que pode ser usado: os microfones deste computador e as saÃ­das com cabo ligado.
pub struct Candidates {
    pub mics: Vec<Choice>,
    /// O microfone padrÃ£o do Windows, se estiver na lista.
    pub default_mic: Option<usize>,
    pub outputs: Vec<Choice>,
}

pub fn candidates() -> Result<Candidates, String> {
    let snapshot = backend::snapshot()?;
    let pairs = snapshot.pairs.unwrap_or_default();
    let virtual_id = |id: &str| pairs.iter().any(|p| p.speaker == id || p.mic == id);
    let inner = backend::lock();
    let service = inner.service.as_ref().ok_or("escolha um papel na tela inicial primeiro")?;

    let local_mics = snapshot.devices.iter().filter(|d| {
        d.available && d.kind == "input" && !d.loopback && d.node.is_none() && !virtual_id(&d.id) && d.mode != "exclusive"
    });
    let mut mics = Vec::new();
    let mut default_mic = None;
    for d in local_mics {
        if d.is_default {
            default_mic = Some(mics.len());
        }
        mics.push(Choice { id: d.id.clone(), name: d.name.clone() });
    }
    let outputs = snapshot
        .devices
        .iter()
        .filter(|d| d.available && d.kind == "output" && !virtual_id(&d.id))
        .filter(|d| service.output_cable_latency_ms(&d.id).is_some())
        .map(|d| Choice {
            id: d.id.clone(),
            name: match &d.node {
                Some(node) => format!("{} Â· {node}", d.name),
                None => d.name.clone(),
            },
        })
        .collect();
    Ok(Candidates { mics, default_mic, outputs })
}

/// Andamento, para a tela.
pub struct Progress {
    pub done: usize,
    pub total: usize,
    pub output: String,
}

/// O resultado de uma saÃ­da.
#[derive(Clone, Debug)]
pub struct Measured {
    pub output: Choice,
    /// Da saÃ­da atÃ© o microfone (mediana), em ms; `None` se o microfone nÃ£o ouviu.
    pub acoustic_ms: Option<f64>,
    /// DiferenÃ§a entre a maior e a menor medida.
    pub spread_ms: f64,
    /// Quantas das tentativas o microfone ouviu.
    pub hits: usize,
    /// LatÃªncia dos cabos atÃ© a saÃ­da (sem os atrasos).
    pub cable_ms: f64,
    /// O atraso de sincronizaÃ§Ã£o que ela tem hoje.
    pub current_delay_ms: u32,
    /// O atraso que deixa ela junto das outras; `None` sem medida.
    pub new_delay_ms: Option<u32>,
}

/// O que o microfone gravou (mono) e quando cada bloco chegou.
struct Recording {
    samples: Vec<f32>,
    /// (Ã­ndice depois do Ãºltimo frame do bloco, instante do callback).
    blocks: Vec<(usize, Instant)>,
}

/// Mede as saÃ­das, uma por vez. Demora uns segundos por saÃ­da: chame numa thread.
pub fn measure(mic: &str, outputs: &[Choice], cancel: &AtomicBool, progress: impl Fn(Progress)) -> Result<Vec<Measured>, String> {
    if outputs.is_empty() {
        return Err("escolha ao menos uma saÃ­da".into());
    }
    let backend = backend::lock().backend.clone().ok_or("escolha um papel na tela inicial primeiro")?;
    let mic_id = Uuid::parse_str(mic).map_err(|e| e.to_string())?;

    // EspaÃ§o para a gravaÃ§Ã£o inteira, reservado antes: o callback nÃ£o aloca.
    let seconds = (outputs.len() * REPEATS) as f64 * SPACING.as_secs_f64() + 3.0;
    let frames = (seconds * SAMPLE_RATE as f64) as usize;
    let recording = Arc::new(Mutex::new(Recording { samples: Vec::with_capacity(frames), blocks: Vec::with_capacity(frames / 16) }));
    let rec = recording.clone();
    let stream = backend
        .open_capture(
            mic_id,
            StreamRequest::default(),
            Box::new(move |buf: &[f32]| {
                let now = Instant::now();
                let mut r = rec.lock().unwrap_or_else(|e| e.into_inner());
                let n = buf.len() / CHANNELS;
                if r.samples.len() + n > r.samples.capacity() || r.blocks.len() == r.blocks.capacity() {
                    return; // cheio
                }
                r.samples.extend(buf.chunks_exact(CHANNELS).map(|f| f.iter().sum::<f32>() / CHANNELS as f32));
                let end = r.samples.len();
                r.blocks.push((end, now));
            }),
        )
        .map_err(|e| format!("nÃ£o foi possÃ­vel abrir o microfone: {e}"))?;
    std::thread::sleep(Duration::from_millis(300)); // o microfone comeÃ§a a mandar

    let total = outputs.len() * REPEATS;
    let mut played: Vec<Vec<Instant>> = vec![Vec::new(); outputs.len()];
    let mut errors: Vec<Option<String>> = vec![None; outputs.len()];
    for (i, output) in outputs.iter().enumerate() {
        for rep in 0..REPEATS {
            if cancel.load(Ordering::SeqCst) {
                return Err("mediÃ§Ã£o cancelada".into());
            }
            progress(Progress { done: i * REPEATS + rep, total, output: output.name.clone() });
            match play(&output.id) {
                Ok(at) => played[i].push(at),
                Err(e) => {
                    errors[i] = Some(e);
                    break;
                }
            }
            std::thread::sleep(SPACING);
        }
    }
    progress(Progress { done: total, total, output: String::new() });
    drop(stream);

    let rec = recording.lock().unwrap_or_else(|e| e.into_inner());
    let clock = Clock::fit(&rec.blocks).ok_or("o microfone nÃ£o mandou Ã¡udio")?;
    let signal = probe::signal();
    let inner = backend::lock();
    let service = inner.service.as_ref().ok_or("o controlador foi fechado")?;
    let devices = service.devices();
    let mut results: Vec<Measured> = outputs
        .iter()
        .zip(&played)
        .map(|(output, times)| {
            let mut hits: Vec<f64> = times
                .iter()
                .filter_map(|&at| {
                    let start = clock.index_at(at.checked_sub(EARLY).unwrap_or(at)).max(0.0) as usize;
                    let end = (clock.index_at(at + WINDOW) as usize + signal.len()).min(rec.samples.len());
                    let (found, confidence) = probe::find(rec.samples.get(start..end)?, signal)?;
                    (confidence >= MIN_CONFIDENCE).then(|| clock.seconds_between(at, start + found) * 1000.0)
                })
                .collect();
            hits.sort_by(f64::total_cmp);
            let enough = hits.len() >= MIN_HITS;
            Measured {
                output: output.clone(),
                acoustic_ms: enough.then(|| hits[hits.len() / 2]),
                spread_ms: if enough { hits[hits.len() - 1] - hits[0] } else { 0.0 },
                hits: hits.len(),
                cable_ms: service.output_cable_latency_ms(&output.id).unwrap_or(0.0),
                current_delay_ms: devices.iter().find(|d| d.id == output.id).map_or(0, |d| d.delay_ms),
                new_delay_ms: None,
            }
        })
        .collect();
    drop(inner);

    if let Some((i, e)) = errors.iter().enumerate().find_map(|(i, e)| e.clone().map(|e| (i, e)))
        && results.iter().all(|r| r.acoustic_ms.is_none())
    {
        return Err(format!("{}: {e}", outputs[i].name));
    }
    plan(&mut results);
    Ok(results)
}

/// Pede o sinal na saÃ­da e espera o motor comeÃ§ar a tocÃ¡-lo.
fn play(output: &str) -> Result<Instant, String> {
    backend::lock().service.as_mut().ok_or("o controlador foi fechado")?.probe(output).map_err(|e| e.to_string())?;
    let deadline = Instant::now() + Duration::from_millis(500);
    loop {
        if let Some(at) = backend::lock().service.as_ref().and_then(|s| s.probe_started(output)) {
            return Ok(at);
        }
        if Instant::now() > deadline {
            return Err("a saÃ­da nÃ£o tocou o sinal".into());
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Os atrasos que deixam as saÃ­das medidas juntas: todas esperam a mais lenta.
fn plan(results: &mut [Measured]) {
    let total = |r: &Measured| r.acoustic_ms.map(|a| a + r.cable_ms);
    let Some(slowest) = results.iter().filter_map(total).reduce(f64::max) else { return };
    for r in results.iter_mut() {
        r.new_delay_ms = total(r).map(|t| ((slowest - t).round() as u32).min(MAX_DELAY_MS));
    }
}

/// O relÃ³gio da gravaÃ§Ã£o: o instante de cada amostra, estimado por uma reta (mÃ­nimos
/// quadrados) entre o Ã­ndice de fim de cada bloco e o instante do callback dele. A reta tira
/// o tremido dos callbacks e acompanha a diferenÃ§a entre o relÃ³gio do microfone e o do sistema.
struct Clock {
    base: Instant,
    /// Segundos depois de `base` da amostra 0.
    offset: f64,
    /// Segundos por amostra.
    slope: f64,
}

impl Clock {
    fn fit(blocks: &[(usize, Instant)]) -> Option<Self> {
        if blocks.len() < 8 {
            return None;
        }
        let base = blocks[0].1;
        let points: Vec<(f64, f64)> = blocks.iter().map(|(k, t)| (*k as f64, t.duration_since(base).as_secs_f64())).collect();
        let n = points.len() as f64;
        let (mx, my) = (points.iter().map(|p| p.0).sum::<f64>() / n, points.iter().map(|p| p.1).sum::<f64>() / n);
        let sxx: f64 = points.iter().map(|p| (p.0 - mx).powi(2)).sum();
        let sxy: f64 = points.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
        let nominal = 1.0 / SAMPLE_RATE as f64;
        let slope = if sxx > 0.0 { sxy / sxx } else { nominal };
        // Um ajuste absurdo (gravaÃ§Ã£o travada) nÃ£o vale.
        if !(nominal * 0.99..=nominal * 1.01).contains(&slope) {
            return None;
        }
        Some(Self { base, offset: my - slope * mx, slope })
    }

    fn seconds(&self, at: Instant) -> f64 {
        match at.checked_duration_since(self.base) {
            Some(d) => d.as_secs_f64(),
            None => -self.base.duration_since(at).as_secs_f64(),
        }
    }

    /// O Ã­ndice (fracionÃ¡rio) da amostra gravada no instante `at`.
    fn index_at(&self, at: Instant) -> f64 {
        (self.seconds(at) - self.offset) / self.slope
    }

    /// Segundos entre `at` e a amostra `index`.
    fn seconds_between(&self, at: Instant, index: usize) -> f64 {
        self.offset + self.slope * index as f64 - self.seconds(at)
    }
}

// ------------------------------------------------------------------ tela

/// O estado do painel de sincronismo (em `Data`).
#[derive(Default)]
pub struct SyncPanel {
    /// O painel está aberto (na direita, no lugar do cabo ou do dispositivo).
    pub open: bool,
    pub mics: Vec<Choice>,
    pub outputs: Vec<Choice>,
    /// Enquanto mede: o pedido de parar.
    pub cancel: Option<Arc<AtomicBool>>,
    pub results: Vec<Measured>,
}

impl SyncPanel {
    pub fn measuring(&self) -> bool {
        self.cancel.is_some()
    }
}

use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;

use crate::generated::main::with_main;
use crate::generated::{FrmMain, ListViewItem};

/// Nomes para uma lista com itens separados por `;`.
fn item(name: &str) -> String {
    name.replace(';', ",")
}

impl FrmMain {
    /// Abre o painel e lê os microfones e as saídas.
    pub(crate) fn sync_open(&mut self, ui: &mut Ui) {
        self.data.sync.open = true;
        self.render_side(ui);
        if self.data.sync.measuring() {
            return;
        }
        self.run(ui, candidates, |frm, ui, result| match result {
            Ok(c) => {
                let mics: Vec<String> = c.mics.iter().map(|m| item(&m.name)).collect();
                let outputs: Vec<String> = c.outputs.iter().map(|o| item(&o.name)).collect();
                frm.cbSyncMic.set_items(ui, &mics);
                frm.cbSyncMic.set_item_index(ui, c.default_mic.or((!mics.is_empty()).then_some(0)).map_or(-1, |i| i as i64));
                frm.lbSyncOutputs.set_items(ui, &outputs);
                let all: Vec<f64> = (0..outputs.len()).map(|i| i as f64).collect();
                frm.lbSyncOutputs.set_selected(ui, &all);
                let status = if c.mics.is_empty() {
                    "Nenhum microfone deste computador disponível (os em modo exclusivo no audioroute não servem)."
                } else if c.outputs.is_empty() {
                    "Nenhuma saída com cabo ligado: ligue os cabos que vão tocar juntos e volte aqui."
                } else {
                    ""
                };
                frm.sync_status(ui, status, "danger");
                frm.btnSyncStart.set_enabled(ui, !c.mics.is_empty() && !c.outputs.is_empty());
                frm.data.sync.mics = c.mics;
                frm.data.sync.outputs = c.outputs;
            }
            Err(e) => frm.sync_status(ui, e, "danger"),
        });
    }

    pub(crate) fn sync_close(&mut self, ui: &mut Ui) {
        self.sync_stop();
        self.data.sync.open = false;
        self.render_side(ui);
    }

    pub(crate) fn sync_stop(&mut self) {
        if let Some(cancel) = &self.data.sync.cancel {
            cancel.store(true, Ordering::SeqCst);
        }
    }

    fn sync_status(&mut self, ui: &mut Ui, text: impl Into<String>, color: &str) {
        self.lblSyncStatus.set_text(ui, text.into());
        self.lblSyncStatus.set_color(ui, ColorRef::token(color));
    }

    pub(crate) fn sync_start(&mut self, ui: &mut Ui) {
        let mic = usize::try_from(self.cbSyncMic.item_index(ui)).ok().and_then(|i| self.data.sync.mics.get(i)).cloned();
        let Some(mic) = mic else { return self.sync_status(ui, "Escolha o microfone.", "danger") };
        let mut picked: Vec<usize> = self.lbSyncOutputs.selected(ui).into_iter().map(|i| i as usize).collect();
        picked.sort_unstable();
        let outputs: Vec<Choice> = picked.iter().filter_map(|&i| self.data.sync.outputs.get(i)).cloned().collect();
        if outputs.is_empty() {
            return self.sync_status(ui, "Escolha ao menos uma saída.", "danger");
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.data.sync.cancel = Some(cancel.clone());
        self.data.sync.results.clear();
        self.sync_running(ui, true);
        self.pbSync.set_max(ui, (outputs.len() * REPEATS) as f64);
        self.pbSync.set_value(ui, 0.0);
        self.sync_status(ui, "Preparando o microfone…", "text_muted");

        let poster = ui.poster();
        std::thread::Builder::new()
            .name("sincronismo".into())
            .spawn(move || {
                let progress = {
                    let poster = poster.clone();
                    move |p: Progress| poster.post(move |ui| with_main(ui, move |frm, ui| frm.sync_progress(ui, p)))
                };
                let result = measure(&mic.id, &outputs, &cancel, progress);
                poster.post(move |ui| with_main(ui, move |frm, ui| frm.sync_done(ui, result)));
            })
            .expect("criar a thread do sincronismo");
    }

    /// Liga e desliga os controles enquanto mede.
    fn sync_running(&mut self, ui: &mut Ui, running: bool) {
        self.btnSyncStart.set_enabled(ui, !running);
        self.btnSyncStop.set_enabled(ui, running);
        self.cbSyncMic.set_enabled(ui, !running);
        self.lbSyncOutputs.set_enabled(ui, !running);
        self.pbSync.set_visible(ui, running);
        if running {
            self.lvSyncResults.set_visible(ui, false);
            self.pnlSyncApply.set_visible(ui, false);
        }
    }

    fn sync_progress(&mut self, ui: &mut Ui, p: Progress) {
        self.pbSync.set_value(ui, p.done as f64);
        if p.done < p.total {
            self.sync_status(ui, format!("Tocando o sinal em \"{}\" ({} de {})…", p.output, p.done + 1, p.total), "text_muted");
        } else {
            self.sync_status(ui, "Analisando o que o microfone ouviu…", "text_muted");
        }
    }

    fn sync_done(&mut self, ui: &mut Ui, result: Result<Vec<Measured>, String>) {
        self.data.sync.cancel = None;
        self.sync_running(ui, false);
        let results = match result {
            Ok(r) => r,
            Err(e) => return self.sync_status(ui, e, "danger"),
        };
        let items: Vec<ListViewItem> = results
            .iter()
            .map(|r| ListViewItem {
                title: r.output.name.clone(),
                detail: match (r.acoustic_ms, r.new_delay_ms) {
                    (Some(a), Some(new)) => format!(
                        "chega ao microfone em {a:.0} ms (±{:.0}) + {:.0} ms dos cabos · atraso {} → {new} ms",
                        r.spread_ms / 2.0,
                        r.cable_ms,
                        r.current_delay_ms
                    ),
                    _ => format!("o microfone não ouviu ({} de {REPEATS}): aumente o volume ou aproxime o microfone", r.hits),
                },
            })
            .collect();
        self.lvSyncResults.set_items(ui, &items);
        self.lvSyncResults.set_visible(ui, true);
        let heard = results.iter().filter(|r| r.acoustic_ms.is_some()).count();
        let changes = results.iter().any(|r| r.new_delay_ms.is_some_and(|n| n != r.current_delay_ms));
        let (text, color) = match heard {
            0 => ("O microfone não ouviu nenhuma saída.", "danger"),
            1 if results.len() > 1 => ("Só uma saída foi ouvida: não há com o que alinhar.", "warning"),
            _ if !changes => ("As saídas já estão juntas: nada a mudar.", "success"),
            _ => ("Pronto. A saída mais lenta fica sem atraso e as outras esperam por ela.", "success"),
        };
        self.sync_status(ui, text, color);
        self.pnlSyncApply.set_visible(ui, changes && heard > 1);
        self.data.sync.results = results;
    }

    pub(crate) fn sync_apply(&mut self, ui: &mut Ui) {
        let changes: Vec<(String, u32)> = self
            .data
            .sync
            .results
            .iter()
            .filter_map(|r| r.new_delay_ms.filter(|&n| n != r.current_delay_ms).map(|n| (r.output.id.clone(), n)))
            .collect();
        self.btnSyncApply.set_enabled(ui, false);
        self.run(
            ui,
            move || changes.iter().map(|(id, ms)| backend::set_delay(id, *ms)).find_map(Result::err),
            |frm, ui, error| {
                frm.btnSyncApply.set_enabled(ui, true);
                match error {
                    Some(e) => frm.sync_status(ui, e, "danger"),
                    None => {
                        frm.pnlSyncApply.set_visible(ui, false);
                        for r in &mut frm.data.sync.results {
                            r.current_delay_ms = r.new_delay_ms.unwrap_or(r.current_delay_ms);
                        }
                        frm.sync_status(ui, "Atrasos aplicados. Meça de novo para conferir.", "success");
                    }
                }
                frm.reload(ui);
            },
        );
    }
}
