//! O motor de áudio e a rede por trás da tela: o papel deste computador, os dispositivos e os
//! cabos.
//!
//! O estado vive numa trava global ([`Inner`]), que a tela e o [`crate::monitor`] dividem. O
//! que pode demorar (abrir um dispositivo, escolher o papel) a tela chama pelo
//! `ui.background`, numa thread; o resto é rápido e roda direto no handler. Os erros voltam
//! como texto, que vai para o usuário.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};

use audioroute_control::{Device, Route, RouteStats, Service};
use audioroute_core::{DeviceLister, IdGenerator};
use audioroute_net::{HubOptions, NetBackend, NetHub, Participant, ParticipantOptions, ParticipantStatus, PeerView};
use audioroute_virtual::{PairView, VirtualBackend};
use audioroute_wasapi::WasapiBackend;
use serde_json::{Value, json};
use uuid::Uuid;

/// Dispositivos deste computador (WASAPI + virtuais do driver) e os dos participantes da rede.
type Backend = NetBackend<VirtualBackend>;

/// O papel deste computador, escolhido na tela inicial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Monta os cabos; na rede, aceita os participantes.
    Controller,
    /// Empresta os dispositivos deste computador ao controlador da rede.
    Participant,
}

#[derive(Default)]
pub(crate) struct Inner {
    role: Option<Role>,
    /// Só os dispositivos deste computador.
    pub(crate) backend: Option<WasapiBackend>,
    /// Alto-falante e microfone virtuais (driver do audioroute).
    virt: Option<VirtualBackend>,
    pub(crate) service: Option<Service<Backend>>,
    /// Controlador: aceita os participantes da rede.
    pub(crate) hub: Option<NetHub>,
    /// Participante: conectado (ou procurando) o controlador.
    participant: Option<Participant>,
}

impl Inner {
    /// Desliga o áudio e a rede e volta ao estado sem papel.
    fn reset(&mut self) {
        self.service = None; // solta o motor: os streams param aqui
        if let Some(hub) = self.hub.take() {
            hub.shutdown();
        }
        if let Some(p) = self.participant.take() {
            p.shutdown();
        }
        self.backend = None;
        self.virt = None;
        self.role = None;
    }

    fn service(&mut self) -> Result<&mut Service<Backend>, String> {
        self.service.as_mut().ok_or_else(|| "escolha um papel na tela inicial primeiro".to_string())
    }

    pub(crate) fn network(&self) -> Network {
        match (&self.hub, &self.participant) {
            (Some(hub), _) => Network::Controller {
                peers: hub.peers(),
                // Para digitar no participante se a descoberta automática falhar.
                address: audioroute_net::local_ip().map(|ip| ip.to_string()),
                port: hub.control_port(),
            },
            (_, Some(p)) => Network::Participant(p.status()),
            _ => Network::None,
        }
    }
}

static STATE: LazyLock<Mutex<Inner>> = LazyLock::new(|| Mutex::new(Inner::default()));

/// A trava do estado. Um pânico com ela presa não derruba o app inteiro.
pub(crate) fn lock() -> MutexGuard<'static, Inner> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// A rede, para a tela.
#[derive(Debug)]
pub enum Network {
    None,
    Controller { peers: Vec<PeerView>, address: Option<String>, port: u16 },
    Participant(ParticipantStatus),
}

/// O que o canvas do controlador mostra.
pub struct Snapshot {
    pub devices: Vec<Device>,
    pub routes: Vec<Route>,
    /// Os pares virtuais do driver; `None` sem o driver instalado.
    pub pairs: Option<Vec<PairView>>,
}

/// Quantos pares virtuais o driver tem.
pub const MAX_PAIRS: u32 = audioroute_virtual::driver::MAX_PAIRS;

// ------------------------------------------------------------------ papel

pub fn role() -> Option<Role> {
    lock().role
}

/// Assume o papel: abre o motor (controlador) ou começa a procurar o controlador
/// (participante). Demora (abre os dispositivos): chame fora da tela.
pub fn set_role(role: Role) -> Result<(), String> {
    let mut inner = lock();
    if inner.role == Some(role) {
        return Ok(()); // já está neste papel
    }
    if inner.role.is_some() {
        return Err("este computador já está em outro papel; use \"Trocar papel\"".into());
    }
    let machine_id = audioroute_wasapi::machine_id().map_err(|e| e.to_string())?;
    let backend = WasapiBackend::new(IdGenerator::new(machine_id.clone()));
    match role {
        Role::Controller => {
            let hub = NetHub::start(computer_name(), machine_id.clone(), HubOptions::default())
                .map_err(|e| format!("não foi possível abrir a rede: {e}"))?;
            let virt = VirtualBackend::new(backend.clone(), &IdGenerator::new(machine_id), Some(data_dir()?.join("virtual.json")));
            // Mostra os pares em uso no Windows e esconde os livres.
            virt.apply_windows();
            let net = NetBackend { local: virt.clone(), hub: hub.clone() };
            match Service::open(net, data_dir()?.join("config.json")) {
                Ok(service) => inner.service = Some(service),
                Err(e) => {
                    hub.shutdown();
                    return Err(e.to_string());
                }
            }
            inner.virt = Some(virt);
            inner.hub = Some(hub);
        }
        Role::Participant => {
            let opts = ParticipantOptions { controller: saved_controller(), ..Default::default() };
            inner.participant = Some(Participant::start(backend.clone(), machine_id, computer_name(), opts));
        }
    }
    inner.backend = Some(backend);
    inner.role = Some(role);
    Ok(())
}

/// Desliga o áudio e a rede (o "Trocar papel" e a saída do app).
pub fn reset() {
    lock().reset();
}

pub fn network() -> Network {
    lock().network()
}

// ----------------------------------------------------------- dispositivos

/// Dispositivos, cabos e pares virtuais do controlador.
pub fn snapshot() -> Result<Snapshot, String> {
    let mut inner = lock();
    let pairs = match &inner.virt {
        Some(v) if v.installed() => Some(v.pairs()),
        _ => None,
    };
    let service = inner.service()?;
    Ok(Snapshot { devices: service.devices(), routes: service.routes(), pairs })
}

/// Só os dispositivos deste computador (a lista do participante).
pub fn local_devices() -> Result<Vec<Device>, String> {
    let backend = lock().backend.clone().ok_or("escolha um papel na tela inicial primeiro")?;
    let list = backend.list().map_err(|e| e.to_string())?;
    Ok(list.iter().map(audioroute_control::device_view).collect())
}

/// Relê os dispositivos do sistema.
pub fn refresh() -> Result<(), String> {
    lock().service()?.refresh().map_err(|e| e.to_string())
}

pub fn connect(from: &str, to: &str) -> Result<(), String> {
    lock().service()?.connect(from, to).map(|_| ()).map_err(|e| e.to_string())
}

pub fn disconnect(from: &str, to: &str) -> Result<(), String> {
    lock().service()?.disconnect(from, to).map_err(|e| e.to_string())
}

pub fn set_gain(from: &str, to: &str, gain: f64) -> Result<(), String> {
    lock().service()?.set_gain(from, to, gain).map_err(|e| e.to_string())
}

pub fn set_mute(from: &str, to: &str, mute: bool) -> Result<(), String> {
    lock().service()?.set_mute(from, to, mute).map_err(|e| e.to_string())
}

pub fn set_delay(id: &str, ms: u32) -> Result<(), String> {
    lock().service()?.set_delay(id, ms).map_err(|e| e.to_string())
}

/// O atraso que ainda vai ser aplicado: arrastar o controle manda um valor por passo, e só o
/// último importa.
static PENDING_DELAY: Mutex<Option<(String, u32)>> = Mutex::new(None);
static DELAY_WORKER: AtomicBool = AtomicBool::new(false);

/// Aplica o atraso numa thread, sem segurar a tela: mudar o atraso recria os cabos do
/// dispositivo e grava a config. Enquanto um valor é aplicado, os que chegam se substituem, e
/// a thread aplica o mais novo em seguida. `failed` recebe o erro de um valor que não entrou.
pub fn set_delay_later(id: &str, ms: u32, failed: impl Fn(String) + Send + 'static) {
    *PENDING_DELAY.lock().unwrap_or_else(|e| e.into_inner()) = Some((id.to_string(), ms));
    if DELAY_WORKER.swap(true, Ordering::AcqRel) {
        return; // a thread que já roda pega este valor
    }
    std::thread::spawn(move || loop {
        let next = PENDING_DELAY.lock().unwrap_or_else(|e| e.into_inner()).take();
        match next {
            Some((id, ms)) => {
                if let Err(e) = set_delay(&id, ms) {
                    failed(e);
                }
            }
            None => {
                DELAY_WORKER.store(false, Ordering::Release);
                // Um valor que chegou entre o `take` e o `store` ficaria parado: volta se
                // ninguém mais pegou a vez.
                let waiting = PENDING_DELAY.lock().unwrap_or_else(|e| e.into_inner()).is_some();
                if !waiting || DELAY_WORKER.swap(true, Ordering::AcqRel) {
                    break;
                }
            }
        }
    });
}

pub fn set_description(id: &str, text: &str) -> Result<(), String> {
    lock().service()?.set_description(id, text).map_err(|e| e.to_string())
}

/// `mode`: "shared" ou "exclusive". Reabre o dispositivo: chame fora da tela.
pub fn set_mode(id: &str, mode: &str) -> Result<(), String> {
    lock().service()?.set_mode(id, mode).map_err(|e| e.to_string())
}

/// `None`: o período padrão do modo. Reabre o dispositivo: chame fora da tela.
pub fn set_period(id: &str, period_ms: Option<f64>) -> Result<(), String> {
    lock().service()?.set_period(id, period_ms).map_err(|e| e.to_string())
}

/// As estatísticas dos cabos ligados (o monitor chama a cada segundo).
pub(crate) fn stats(inner: &mut Inner) -> Vec<RouteStats> {
    inner.service.as_mut().map(Service::stats).unwrap_or_default()
}

/// Faz o Windows tocar tudo (vídeos, jogos, notificações) na saída `id`. É o cabo fixo que
/// sai do nó "Windows" no canvas.
pub fn set_windows_output(id: &str) -> Result<(), String> {
    let mut inner = lock();
    let backend = inner.backend.clone().ok_or("escolha um papel na tela inicial primeiro")?;
    let virt = inner.virt.clone();
    let service = inner.service()?;
    let device = service.devices().into_iter().find(|d| d.id == id).ok_or_else(|| format!("dispositivo {id} não encontrado"))?;
    if device.node.is_some() {
        return Err("o som do Windows só pode ir para uma saída deste computador".into());
    }
    if device.mode == "exclusive" {
        return Err(format!("\"{}\" está em modo exclusivo no audioroute: o Windows não conseguiria tocar nele", device.name));
    }
    let mut uuid = Uuid::parse_str(id).map_err(|e| e.to_string())?;
    // Cabo do Windows até a entrada "Alto-falantes (audioroute)": o padrão do Windows vira o
    // alto-falante virtual, e o som dos programas entra no canvas.
    if let Some(speaker) = virt.as_ref().and_then(|v| v.windows_speaker(uuid)) {
        uuid = speaker;
    }
    backend.set_default_output(uuid).map_err(|e| e.to_string())?;
    service.refresh().map_err(|e| e.to_string())
}

// ------------------------------------------------------- pares virtuais

/// Usa um par livre do driver com o nome. Devolve o que o Windows não aceitou.
pub fn virtual_add(name: &str) -> Result<Vec<String>, String> {
    virtual_change(|v| v.add_pair(name).map(|_| ()))
}

pub fn virtual_rename(pair: u32, name: &str) -> Result<Vec<String>, String> {
    virtual_change(|v| v.rename_pair(pair, name))
}

pub fn virtual_remove(pair: u32) -> Result<Vec<String>, String> {
    virtual_change(|v| v.remove_pair(pair))
}

/// Muda os pares virtuais, aplica no Windows e recarrega os dispositivos. Devolve os avisos do
/// Windows (ex.: sem permissão para renomear).
fn virtual_change(change: impl FnOnce(&VirtualBackend) -> Result<(), String>) -> Result<Vec<String>, String> {
    let mut inner = lock();
    let virt = inner.virt.clone().ok_or("os dispositivos virtuais só existem no controlador principal")?;
    change(&virt)?;
    let warnings = virt.apply_windows();
    if let Some(s) = inner.service.as_mut() {
        s.refresh().map_err(|e| e.to_string())?;
    }
    Ok(warnings)
}

// --------------------------------------------------------------- rede

/// O endereço do controlador digitado no participante; `None` volta à busca automática.
pub fn set_controller_address(address: Option<&str>) -> Result<ParticipantStatus, String> {
    let address = address.map(str::trim).filter(|a| !a.is_empty());
    if let Some(a) = address {
        audioroute_net::resolve(a).map_err(|e| format!("endereço \"{a}\" inválido: {e}"))?;
    }
    save_controller(address)?;
    let inner = lock();
    let p = inner.participant.as_ref().ok_or("este computador não está no papel de participante")?;
    p.set_controller(address.map(str::to_owned));
    Ok(p.status())
}

// ------------------------------------------------------------ arquivos

/// `%APPDATA%\com.audioroute.app`: a mesma pasta das versões anteriores, para o config e o
/// layout continuarem valendo.
fn data_dir() -> Result<PathBuf, String> {
    let appdata = std::env::var_os("APPDATA").ok_or("variável APPDATA não definida")?;
    Ok(PathBuf::from(appdata).join("com.audioroute.app"))
}

/// Nome deste computador na rede.
fn computer_name() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "computador".into())
}

/// Endereço do controlador digitado no participante (participant.json).
fn saved_controller() -> Option<String> {
    let text = std::fs::read_to_string(data_dir().ok()?.join("participant.json")).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    v.get("controller").and_then(Value::as_str).map(str::to_owned)
}

fn save_controller(address: Option<&str>) -> Result<(), String> {
    let dir = data_dir()?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&json!({ "controller": address })).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("participant.json"), text).map_err(|e| e.to_string())
}

/// As posições dos nós no canvas (layout.json: `{ "<id>": { "x": 0, "y": 0 } }`).
pub fn load_layout() -> HashMap<String, (f32, f32)> {
    let Ok(dir) = data_dir() else { return HashMap::new() };
    let Ok(text) = std::fs::read_to_string(dir.join("layout.json")) else { return HashMap::new() };
    let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&text) else { return HashMap::new() };
    map.into_iter()
        .filter_map(|(id, p)| Some((id, (p.get("x")?.as_f64()? as f32, p.get("y")?.as_f64()? as f32))))
        .collect()
}

pub fn save_layout(layout: &HashMap<String, (f32, f32)>) -> Result<(), String> {
    let dir = data_dir()?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let map: serde_json::Map<String, Value> = layout.iter().map(|(id, (x, y))| (id.clone(), json!({ "x": x, "y": y }))).collect();
    std::fs::write(dir.join("layout.json"), Value::Object(map).to_string()).map_err(|e| e.to_string())
}
