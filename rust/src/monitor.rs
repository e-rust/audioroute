//! A thread que acompanha o motor e manda à tela o que mudou, pela fila da tela (`Poster`):
//!
//! - os níveis (~20×/s), só com a janela à vista;
//! - a cada segundo, a manutenção do serviço (dispositivos que caíram, cabos esperando), as
//!   estatísticas dos cabos e a rede;
//! - a cada 3 s, a lista de endpoints do Windows (dispositivo plugado, padrão trocado fora do
//!   app), e os participantes que entraram ou saíram.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use aylis::prelude::{Poster, Ui};
use audioroute_control::RouteStats;
use audioroute_net::NetHub;
use audioroute_wasapi::SystemMeter;
use uuid::Uuid;

use crate::backend::{self, Network};

const LEVELS_INTERVAL: Duration = Duration::from_millis(50);
const TICK_INTERVAL: Duration = Duration::from_secs(1);
/// De quanto em quanto tempo a lista de endpoints é relida.
const ENDPOINTS_INTERVAL: Duration = Duration::from_secs(3);

/// A janela está à vista (não escondida na bandeja nem minimizada): só então os medidores
/// andam.
static VISIBLE: AtomicBool = AtomicBool::new(true);

pub fn set_visible(visible: bool) {
    VISIBLE.store(visible, Ordering::SeqCst);
}

/// O que a thread manda para a tela.
pub enum Update {
    /// Nível de cada dispositivo (id → 0..1), o maior entre o Windows e o motor.
    Levels(HashMap<String, f32>),
    /// Estatísticas dos cabos ligados.
    Stats(Vec<RouteStats>),
    Network(Network),
    /// Dispositivos ou cabos mudaram sozinhos: a tela recarrega.
    Changed,
}

/// Sobe a thread. `deliver` roda na tela, uma vez por atualização.
pub fn start(poster: Poster, deliver: fn(&mut Ui, Update)) {
    let send = move |update: Update| poster.post(move |ui| deliver(ui, update));
    std::thread::Builder::new()
        .name("monitor".into())
        .spawn(move || run(send))
        .expect("criar a thread do monitor");
}

fn run(send: impl Fn(Update)) {
    // Medidor do sistema: COM, então vive só nesta thread.
    let mut meter = SystemMeter::new().ok();
    let mut endpoints: Vec<(Uuid, String)> = Vec::new();
    let mut last_snapshot: Vec<(Uuid, bool)> = Vec::new();
    let (mut last_tick, mut last_endpoints) = (Instant::now(), Instant::now() - ENDPOINTS_INTERVAL);

    loop {
        std::thread::sleep(LEVELS_INTERVAL);

        let backend = backend::lock().backend.clone();
        let Some(backend) = backend else {
            endpoints.clear();
            last_snapshot.clear();
            continue;
        };
        if last_endpoints.elapsed() >= ENDPOINTS_INTERVAL {
            last_endpoints = Instant::now();
            if let Ok(list) = backend.endpoints() {
                // Dispositivo plugado/desplugado ou padrão trocado fora do app (configurações
                // de som): a tela precisa saber.
                let snapshot: Vec<(Uuid, bool)> = list.iter().map(|e| (e.info.id, e.info.is_default)).collect();
                if !last_snapshot.is_empty() && snapshot != last_snapshot {
                    if let Some(s) = backend::lock().service.as_mut() {
                        let _ = s.refresh();
                    }
                    send(Update::Changed);
                }
                last_snapshot = snapshot;
                endpoints = list.into_iter().map(|e| (e.info.id, e.endpoint_id)).collect();
            }
        }

        // Participante entrou, saiu ou mudou de dispositivos.
        let net_changed = {
            let mut inner = backend::lock();
            let changed = inner.hub.as_ref().is_some_and(NetHub::take_changed);
            if changed && let Some(s) = inner.service.as_mut() {
                let _ = s.refresh();
            }
            changed
        };
        if net_changed {
            send(Update::Changed);
        }

        let visible = VISIBLE.load(Ordering::SeqCst);
        let tick = last_tick.elapsed() >= TICK_INTERVAL;
        if !visible && !tick {
            continue; // escondida na bandeja: sem medidores
        }

        // Nível do Windows (inclui outros programas) e do motor; vale o maior.
        let mut levels: HashMap<String, f32> = HashMap::new();
        if visible && let Some(m) = meter.as_mut() {
            let peaks = m.peaks(endpoints.iter().map(|(id, e)| (*id, e.as_str())));
            levels.extend(peaks.into_iter().map(|(id, p)| (id.to_string(), p)));
        }
        let (engine_levels, stats, changed) = {
            let mut inner = backend::lock();
            match inner.service.as_mut() {
                Some(s) if tick => {
                    let changed = s.tick();
                    let levels = s.levels();
                    (levels, Some(backend::stats(&mut inner)), changed)
                }
                Some(s) => (s.levels(), None, false),
                None => (HashMap::new(), None, false),
            }
        };
        if visible {
            for (id, peak) in engine_levels {
                let e = levels.entry(id.to_string()).or_default();
                *e = e.max(peak);
            }
            send(Update::Levels(levels));
        }

        if tick {
            last_tick = Instant::now();
            send(Update::Network(backend::network()));
            if let Some(stats) = stats.filter(|_| visible) {
                send(Update::Stats(stats));
            }
            if changed {
                // Um cabo ligou ou caiu sozinho: a tela recarrega.
                send(Update::Changed);
            }
        }
    }
}
