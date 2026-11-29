//! A tela do controlador principal: os dispositivos são nós do `NodeGraph` e os cabos são as
//! rotas. Arrastar da porta de uma entrada (à direita) até uma saída cria o cabo; clicar num
//! cabo ou num nó abre o painel da direita.
//!
//! O nó fixo "Windows" tem sempre um cabo até a saída padrão do sistema: ligar o Windows em
//! outra saída troca o padrão do Windows. Esse cabo não sai.
//!
//! Os nós e os cabos são dados do `NodeGraph` (não componentes): a cada recarga, o canvas
//! recebe a lista nova e mantém a vista.

use std::collections::{HashMap, HashSet};

use aylis::controls::NodeGraph;
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use audioroute_control::{Device, Route, RouteStats};
use audioroute_virtual::PairView;

use crate::backend::{self, MAX_PAIRS, Network};
use crate::generated::main::Selection;
use crate::generated::FrmMain;

/// O nó fixo "Windows" e o cabo dele (não são dispositivos).
const WINDOWS: &str = "windows";
const WINDOWS_CABLE: &str = "windows->default";

/// Grade do canvas: as colunas das entradas e das saídas e a altura de uma linha.
const GRID: f32 = 24.0;
const INPUT_X: f32 = 0.0;
const OUTPUT_X: f32 = 24.0 * GRID;
const ROW_HEIGHT: f32 = 4.0 * GRID;

/// Volume do cabo no painel, em dB.
const MIN_DB: f64 = -40.0;
const MAX_DB: f64 = 12.0;
/// Atraso máximo de um dispositivo, em ms.
const MAX_DELAY: f64 = 5000.0;
/// Os períodos da lista (depois do "Automático"); o motor arredonda para o que o hardware aceitar.
const PERIODS: [f64; 9] = [1.0, 2.0, 2.67, 3.0, 4.0, 5.0, 8.0, 10.0, 20.0];

pub(crate) fn route_id(from: &str, to: &str) -> String {
    format!("{from}->{to}")
}

/// Ganho linear em dB, como o painel mostra ("+3.0 dB", "−6.0 dB", "−∞ dB").
pub(crate) fn format_gain(gain: f64) -> String {
    if gain <= 0.0 {
        return "−∞ dB".into();
    }
    let db = 20.0 * gain.log10();
    let sign = if db > 0.05 {
        "+"
    } else if db < -0.05 {
        "−"
    } else {
        ""
    };
    format!("{sign}{:.1} dB", db.abs())
}

fn gain_to_db(gain: f64) -> f64 {
    if gain <= 0.0 { MIN_DB } else { (20.0 * gain.log10()).clamp(MIN_DB, MAX_DB) }
}

fn db_to_gain(db: f64) -> f64 {
    if db <= MIN_DB { 0.0 } else { 10f64.powf(db / 20.0) }
}

/// Pico (0–1) na escala do medidor: dB de −60 a 0, como o ouvido percebe.
pub(crate) fn meter_fraction(peak: f32) -> f32 {
    if peak <= 0.0 {
        return 0.0;
    }
    ((20.0 * peak.log10() + 60.0) / 60.0).clamp(0.0, 1.0)
}

impl FrmMain {
    // ------------------------------------------------------------ carga

    pub(crate) fn controller_start(&mut self, ui: &mut Ui) {
        self.data.layout = backend::load_layout();
        self.data.fitted = false;
        self.data.selection = Selection::None;
        self.reload(ui);
    }

    /// Relê dispositivos, cabos e pares virtuais e redesenha.
    pub(crate) fn reload(&mut self, ui: &mut Ui) {
        self.run(ui, backend::snapshot, |frm, ui, result| match result {
            Ok(snapshot) => {
                frm.data.devices = snapshot.devices;
                frm.data.routes = snapshot.routes;
                frm.data.pairs = snapshot.pairs;
                // Se o item escolhido sumiu, o painel fecha.
                if frm.selected_route().is_none() && frm.selected_device().is_none() {
                    frm.data.selection = Selection::None;
                }
                let can_add = frm.data.pairs.as_ref().is_some_and(|p| (p.len() as u32) < MAX_PAIRS);
                frm.btnAddPair.set_visible(ui, can_add);
                frm.render_graph(ui);
                frm.render_side(ui);
                if !frm.data.fitted && !frm.data.devices.is_empty() {
                    frm.data.fitted = true;
                    if let Some(graph) = ui.get_mut::<NodeGraph>(frm.ngRoutes.id) {
                        graph.fit();
                    }
                }
            }
            Err(e) => frm.message(ui, e),
        });
    }

    /// Uma ação no motor fora da tela; mostra o erro, se houver, e recarrega.
    pub(crate) fn act(&mut self, ui: &mut Ui, work: impl FnOnce() -> Result<(), String> + Send + 'static) {
        self.run(ui, work, |frm, ui, result| {
            if let Err(e) = result {
                frm.message(ui, e);
            }
            frm.reload(ui);
        });
    }

    /// Como [`act`](Self::act), para os pares virtuais: avisa o que o Windows não aceitou.
    pub(crate) fn act_warn(&mut self, ui: &mut Ui, work: impl FnOnce() -> Result<Vec<String>, String> + Send + 'static) {
        self.run(ui, work, |frm, ui, result| {
            match result {
                Ok(w) if !w.is_empty() => frm.message(ui, format!("O Windows não aceitou: {}", w.join("; "))),
                Ok(_) => {}
                Err(e) => frm.message(ui, e),
            }
            frm.reload(ui);
        });
    }

    // ------------------------------------------------------ dados derivados

    fn device(&self, id: &str) -> Option<&Device> {
        self.data.devices.iter().find(|d| d.id == id)
    }

    fn pair_of(&self, id: &str) -> Option<&PairView> {
        self.data.pairs.as_ref()?.iter().find(|p| p.speaker == id || p.mic == id)
    }

    fn is_virtual_speaker(&self, id: &str) -> bool {
        self.data.pairs.as_ref().is_some_and(|p| p.iter().any(|p| p.speaker == id))
    }

    /// A saída do Windows: uma saída deste computador, ou o alto-falante virtual (aí o som dos
    /// programas entra no canvas por ele).
    fn windows_output(&self) -> Option<&Device> {
        self.data
            .devices
            .iter()
            .find(|d| d.is_default && d.available && d.node.is_none() && (d.kind == "output" || self.is_virtual_speaker(&d.id)))
    }

    fn name_of(&self, id: &str) -> String {
        self.device(id).map_or_else(|| id.to_string(), |d| d.name.clone())
    }

    pub(crate) fn selected_route(&self) -> Option<&Route> {
        match &self.data.selection {
            Selection::Cable(id) => self.data.routes.iter().find(|r| route_id(&r.from, &r.to) == *id),
            _ => None,
        }
    }

    pub(crate) fn selected_device(&self) -> Option<&Device> {
        match &self.data.selection {
            Selection::Device(id) => self.device(id),
            _ => None,
        }
    }

    pub(crate) fn selected_pair(&self) -> Option<&PairView> {
        self.selected_device().and_then(|d| self.pair_of(&d.id))
    }

    fn visible_devices(&self) -> Vec<&Device> {
        let cabled: HashSet<&str> = self.data.routes.iter().flat_map(|r| [r.from.as_str(), r.to.as_str()]).collect();
        // O botão "Loopbacks" pode escondê-los; os que têm cabo sempre aparecem.
        self.data.devices.iter().filter(|d| !d.loopback || self.data.show_loopbacks || cabled.contains(d.id.as_str())).collect()
    }

    // ----------------------------------------------------------- canvas

    fn device_node(&self, ui: &Ui, d: &Device, position: PointF) -> GraphNode {
        let theme = ui.theme();
        let pair = self.pair_of(&d.id);
        let speaker = self.is_virtual_speaker(&d.id);
        let (icon, token) = if d.loopback {
            ("repeat", "loopback")
        } else if d.kind == "output" {
            (if pair.is_some() { "mic" } else { "volume" }, "output")
        } else {
            (if speaker { "volume" } else { "mic" }, "input")
        };
        let token = if !d.available {
            "offline"
        } else if pair.is_some() {
            "virtual"
        } else {
            token
        };
        let subtitle = if !d.description.is_empty() {
            d.description.clone()
        } else if speaker {
            "Os programas tocam nele; entra aqui".into()
        } else if pair.is_some() {
            "Sai como microfone nos programas".into()
        } else if d.loopback {
            "Captura o que toca nesta saída".into()
        } else if d.kind == "output" {
            "Saída".into()
        } else {
            "Entrada".into()
        };
        let mut node = GraphNode::new(d.id.clone(), d.name.clone(), position.x, position.y).subtitle(subtitle).icon(icon).color(theme.color(token)).level(0.0);
        // Entradas só têm a porta de saída (de onde o cabo sai); saídas, só a de entrada. O
        // alto-falante virtual recebe também o cabo do Windows.
        node.has_output = d.kind != "output";
        node.has_input = d.kind == "output" || speaker;
        if let Some(n) = &d.node {
            node = node.badge(format!("em {n}"));
        }
        if let Some(p) = pair {
            node = node.badge(format!("virtual {}", p.pair + 1));
        }
        if d.is_default {
            node = node.badge("padrão");
        }
        if d.mode == "exclusive" {
            node = node.badge("exclusivo");
        }
        if let Some(s) = &d.stream {
            node = node.badge(format!("{:.1} ms", s.period_ms));
        }
        if d.delay_ms > 0 {
            node = node.badge(format!("+{} ms", d.delay_ms));
        }
        if !d.available {
            node = node.badge("desconectado");
        }
        node
    }

    /// Passa os dispositivos e os cabos para o canvas, mantendo a vista e o que o usuário
    /// arrastou.
    pub(crate) fn render_graph(&mut self, ui: &mut Ui) {
        let visible: Vec<Device> = self.visible_devices().into_iter().cloned().collect();
        let out = self.windows_output().cloned();
        let existing: HashMap<String, PointF> = ui
            .get::<NodeGraph>(self.ngRoutes.id)
            .map(|g| g.nodes().iter().map(|n| (n.id.clone(), n.position)).collect())
            .unwrap_or_default();
        // Vale a posição que está no canvas (inclusive a de um nó sendo arrastado, que só vai
        // para o layout ao soltar); o layout salvo, só para quem ainda não está nele.
        let place = |id: &str, fallback: PointF| {
            existing.get(id).copied().or_else(|| self.data.layout.get(id).map(|&(x, y)| PointF::new(x, y))).unwrap_or(fallback)
        };

        let mut nodes = Vec::new();
        let (mut left, mut right) = (0.0f32, 0.0f32);
        for d in &visible {
            let fallback = if d.kind == "output" {
                right += 1.0;
                PointF::new(OUTPUT_X, (right - 1.0) * ROW_HEIGHT)
            } else {
                left += 1.0;
                PointF::new(INPUT_X, (left - 1.0) * ROW_HEIGHT)
            };
            nodes.push(self.device_node(ui, d, place(&d.id, fallback)));
        }
        // O som de todos os programas; o medidor mostra o que toca na saída padrão.
        let subtitle = out.as_ref().map_or_else(|| "Sem saída padrão".to_string(), |o| format!("Tocando em {}", o.name));
        let windows = place(WINDOWS, PointF::new(INPUT_X, -1.5 * ROW_HEIGHT));
        nodes.push(GraphNode::new(WINDOWS, "Windows", windows.x, windows.y).subtitle(subtitle).icon("monitor").color(ui.theme().color("windows")).source().level(0.0));

        let mut cables = Vec::new();
        let ids: HashSet<&str> = visible.iter().map(|d| d.id.as_str()).collect();
        for r in self.data.routes.iter().filter(|r| ids.contains(r.from.as_str()) && ids.contains(r.to.as_str())) {
            let id = route_id(&r.from, &r.to);
            let problems = self.data.stats.get(&id).is_some_and(|s| s.underruns + s.resyncs > 0);
            let mut cable = GraphCable::new(id, r.from.clone(), r.to.clone())
                .label(if r.mute { "mudo".to_string() } else { format_gain(r.gain) })
                .dashed(!r.active || r.mute);
            if problems && r.active && !r.mute {
                cable.color = Some(ui.theme().color("warning"));
            }
            cables.push(cable);
        }
        if let Some(o) = &out {
            let mut cable = GraphCable::new(WINDOWS_CABLE, WINDOWS, o.id.clone()).label("padrão do Windows");
            cable.color = Some(ui.theme().color("windows"));
            cables.push(cable);
        }

        let selection = match &self.data.selection {
            Selection::None => GraphSelection::None,
            Selection::Device(id) => GraphSelection::Node(id.clone()),
            Selection::Cable(id) => GraphSelection::Cable(id.clone()),
        };
        let Some(graph) = ui.get_mut::<NodeGraph>(self.ngRoutes.id) else { return };
        let keep_nodes: HashSet<String> = nodes.iter().map(|n| n.id.clone()).collect();
        let gone: Vec<String> = graph.nodes().iter().filter(|n| !keep_nodes.contains(&n.id)).map(|n| n.id.clone()).collect();
        for id in gone {
            graph.remove_node(&id);
        }
        for n in nodes {
            // O nível que já estava (o monitor atualiza a cada 50 ms).
            let level = graph.node(&n.id).and_then(|old| old.level);
            let mut n = n;
            n.level = level.or(n.level);
            graph.add_node(n);
        }
        let keep_cables: HashSet<String> = cables.iter().map(|c| c.id.clone()).collect();
        let gone: Vec<String> = graph.cables().iter().filter(|c| !keep_cables.contains(&c.id)).map(|c| c.id.clone()).collect();
        for id in gone {
            graph.disconnect(&id);
        }
        for c in cables {
            graph.connect(c);
        }
        graph.select(selection);
    }

    pub(crate) fn controller_levels(&mut self, ui: &mut Ui, levels: &HashMap<String, f32>) {
        let windows = self.windows_output().map(|d| d.id.clone());
        let Some(graph) = ui.get_mut::<NodeGraph>(self.ngRoutes.id) else { return };
        let ids: Vec<String> = graph.nodes().iter().map(|n| n.id.clone()).collect();
        for id in ids {
            let source = if id == WINDOWS { windows.as_deref() } else { Some(id.as_str()) };
            let peak = source.and_then(|s| levels.get(s)).copied().unwrap_or(0.0);
            graph.set_level(&id, meter_fraction(peak));
        }
    }

    pub(crate) fn controller_stats(&mut self, ui: &mut Ui, stats: Vec<RouteStats>) {
        self.data.stats = stats.into_iter().map(|s| (route_id(&s.from, &s.to), s)).collect();
        self.render_graph(ui);
        if self.selected_route().is_some() {
            self.render_side(ui);
        }
    }

    pub(crate) fn controller_network(&mut self, ui: &mut Ui, net: &Network) {
        let Network::Controller { peers, address, port } = net else { return };
        // O endereço que se digita no participante quando ele não acha este computador sozinho.
        let here = address.as_ref().map(|a| if *port != 47801 { format!("{a}:{port}") } else { a.clone() });
        let count = match peers.len() {
            0 => "Rede: nenhum participante".to_string(),
            1 => "Rede: 1 computador".to_string(),
            n => format!("Rede: {n} computadores"),
        };
        let text = match &here {
            Some(h) => format!("{count} · este computador: {h}"),
            None => count,
        };
        self.lblNetwork.set_text(ui, text);
        self.lblNetwork.set_color(ui, ColorRef::token(if peers.is_empty() { "text_muted" } else { "success" }));
        let mut hint: Vec<String> = peers.iter().map(|p| format!("{} ({}): {} dispositivos", p.name, p.address, p.devices)).collect();
        if peers.is_empty() {
            hint.push("Abra o audioroute em outro computador da mesma rede e escolha \"Participante\".".into());
        }
        if let Some(h) = here {
            hint.push(format!("Se ele não achar este computador sozinho, digite lá: {h}"));
        }
        self.lblNetwork.set_hint(ui, hint.join("\n"));
    }

    // -------------------------------------------------------- seleção

    pub(crate) fn select(&mut self, ui: &mut Ui, selection: Selection) {
        // Escolher outra coisa no canvas fecha o sincronismo (menos durante a medição).
        if selection != Selection::None && !self.data.sync.measuring() {
            self.data.sync.open = false;
        }
        self.data.selection = selection;
        self.render_graph(ui);
        self.render_side(ui);
    }

    pub(crate) fn node_click(&mut self, ui: &mut Ui, id: String) {
        let selection = if id == WINDOWS { Selection::None } else { Selection::Device(id) };
        self.select(ui, selection);
    }

    pub(crate) fn cable_click(&mut self, ui: &mut Ui, id: String) {
        let selection = if id == WINDOWS_CABLE { Selection::None } else { Selection::Cable(id) };
        self.select(ui, selection);
    }

    pub(crate) fn node_moved(&mut self, ui: &mut Ui, id: &str) {
        let Some(position) = ui.get::<NodeGraph>(self.ngRoutes.id).and_then(|g| g.node(id)).map(|n| n.position) else { return };
        self.data.layout.insert(id.to_string(), (position.x, position.y));
        if let Err(e) = backend::save_layout(&self.data.layout) {
            self.message(ui, e);
        }
    }

    /// O canvas criou um cabo novo (`caboN`): vira uma rota no motor, ou a saída do Windows.
    pub(crate) fn cable_created(&mut self, ui: &mut Ui, id: &str) {
        let Some(graph) = ui.get_mut::<NodeGraph>(self.ngRoutes.id) else { return };
        let Some(cable) = graph.cable(id).cloned() else { return };
        // O cabo de verdade chega na recarga, com o id da rota.
        graph.disconnect(id);
        let (from, to) = (cable.from, cable.to);
        if from == WINDOWS {
            if self.windows_output().is_some_and(|o| o.id == to) {
                return self.render_graph(ui);
            }
            if !self.device(&to).is_some_and(|d| d.available) {
                self.message(ui, "A saída precisa estar conectada ao computador");
                return self.render_graph(ui);
            }
            return self.act(ui, move || backend::set_windows_output(&to));
        }
        let (Some(source), Some(target)) = (self.device(&from), self.device(&to)) else { return };
        if source.kind != "input" || target.kind != "output" {
            self.message(ui, "O alto-falante virtual só recebe o cabo do Windows: ligue uma entrada numa saída");
            return self.render_graph(ui);
        }
        let route = route_id(&from, &to);
        if self.data.routes.iter().any(|r| route_id(&r.from, &r.to) == route) {
            // Já existe: só escolhe.
            return self.select(ui, Selection::Cable(route));
        }
        if !source.available || !target.available {
            self.message(ui, "Os dois dispositivos precisam estar conectados ao computador");
            return self.render_graph(ui);
        }
        self.data.selection = Selection::Cable(route);
        self.act(ui, move || backend::connect(&from, &to));
    }

    /// O Delete no canvas apagou o cabo `id`.
    pub(crate) fn cable_deleted(&mut self, ui: &mut Ui, id: &str) {
        if id == WINDOWS_CABLE {
            self.message(ui, "O cabo do Windows não sai: para trocar a saída, ligue o nó Windows em outra saída");
            return self.render_graph(ui);
        }
        let Some(route) = self.data.routes.iter().find(|r| route_id(&r.from, &r.to) == id).cloned() else { return };
        self.data.selection = Selection::None;
        self.act(ui, move || backend::disconnect(&route.from, &route.to));
    }

    pub(crate) fn remove_selected_cable(&mut self, ui: &mut Ui) {
        let Some(route) = self.selected_route().cloned() else { return };
        self.data.selection = Selection::None;
        self.act(ui, move || backend::disconnect(&route.from, &route.to));
    }

    // ------------------------------------------------------ painel do cabo

    pub(crate) fn cable_gain(&mut self, ui: &mut Ui, db: f64) {
        let Some(route) = self.selected_route().cloned() else { return };
        let gain = db_to_gain(db);
        self.lblGainValue.set_text(ui, format_gain(gain));
        match backend::set_gain(&route.from, &route.to, gain) {
            Ok(()) => {
                if let Some(r) = self.data.routes.iter_mut().find(|r| r.from == route.from && r.to == route.to) {
                    r.gain = gain;
                }
                self.render_graph(ui);
            }
            Err(e) => self.message(ui, e),
        }
    }

    pub(crate) fn cable_mute(&mut self, ui: &mut Ui, mute: bool) {
        let Some(route) = self.selected_route().cloned() else { return };
        match backend::set_mute(&route.from, &route.to, mute) {
            Ok(()) => {
                if let Some(r) = self.data.routes.iter_mut().find(|r| r.from == route.from && r.to == route.to) {
                    r.mute = mute;
                }
                self.render_graph(ui);
                self.render_side(ui);
            }
            Err(e) => self.message(ui, e),
        }
    }

    // ------------------------------------------------ painel do dispositivo

    pub(crate) fn device_mode(&mut self, ui: &mut Ui, index: i64) {
        let Some(d) = self.selected_device().cloned() else { return };
        if index == 1 && d.loopback {
            self.message(ui, "Loopback só funciona em modo compartilhado");
            return self.render_side(ui);
        }
        let mode = if index == 1 { "exclusive" } else { "shared" };
        self.act(ui, move || backend::set_mode(&d.id, mode));
    }

    pub(crate) fn device_period(&mut self, ui: &mut Ui, index: i64) {
        let Some(d) = self.selected_device().cloned() else { return };
        let period = usize::try_from(index - 1).ok().and_then(|i| PERIODS.get(i)).copied();
        self.act(ui, move || backend::set_period(&d.id, period));
    }

    pub(crate) fn device_delay(&mut self, ui: &mut Ui, ms: f64) {
        let Some(d) = self.selected_device().cloned() else { return };
        let ms = ms.round().clamp(0.0, MAX_DELAY) as u32;
        self.data.filling = true;
        self.nbDelay.set_value(ui, ms as f64);
        self.tbDelay.set_value(ui, ms.min(500) as f64);
        self.data.filling = false;
        if ms == d.delay_ms {
            return;
        }
        // A tela muda já; o motor, numa thread (recriar os cabos a cada passo do arraste
        // travava o controle). Se o valor não entrar, a recarga mostra o que valeu.
        if let Some(dev) = self.data.devices.iter_mut().find(|x| x.id == d.id) {
            dev.delay_ms = ms;
        }
        self.render_graph(ui);
        let poster = ui.poster();
        backend::set_delay_later(&d.id, ms, move |e| {
            poster.post(move |ui| {
                crate::generated::main::with_main(ui, move |frm, ui| {
                    frm.message(ui, e);
                    frm.reload(ui);
                })
            })
        });
    }

    pub(crate) fn device_description(&mut self, ui: &mut Ui) {
        let Some(d) = self.selected_device().cloned() else { return };
        let text = self.mmDescription.text(ui).trim().to_string();
        if text == d.description {
            return;
        }
        match backend::set_description(&d.id, &text) {
            Ok(()) => {
                if let Some(dev) = self.data.devices.iter_mut().find(|x| x.id == d.id) {
                    dev.description = text;
                }
                self.render_graph(ui);
            }
            Err(e) => self.message(ui, e),
        }
    }

    pub(crate) fn rename_selected_pair(&mut self, ui: &mut Ui) {
        let Some(pair) = self.selected_pair().map(|p| (p.pair, p.name.clone())) else { return };
        let name = self.edPairName.text(ui).trim().to_string();
        if name != pair.1 {
            self.act_warn(ui, move || backend::virtual_rename(pair.0, &name));
        }
    }

    // ------------------------------------------------------------ painel

    /// Mostra o painel do que está escolhido (ou nenhum).
    pub(crate) fn render_side(&mut self, ui: &mut Ui) {
        // O sincronismo, aberto, fica no lugar do cabo e do dispositivo.
        let sync = self.data.sync.open;
        let route = self.selected_route().cloned().filter(|_| !sync);
        let device = self.selected_device().cloned().filter(|_| !sync);
        self.pnlSide.set_visible(ui, sync || route.is_some() || device.is_some());
        self.sbxSync.set_visible(ui, sync);
        self.sbxCable.set_visible(ui, route.is_some());
        self.sbxDevice.set_visible(ui, device.is_some());
        self.data.filling = true;
        if let Some(r) = route {
            self.fill_cable(ui, &r);
        } else if let Some(d) = device {
            self.fill_device(ui, &d);
        }
        self.data.filling = false;
    }

    fn fill_cable(&mut self, ui: &mut Ui, r: &Route) {
        let stats = self.data.stats.get(&route_id(&r.from, &r.to)).cloned();
        self.lblCablePath.set_text(ui, format!("{} → {}", self.name_of(&r.from), self.name_of(&r.to)));
        self.tbGain.set_value(ui, gain_to_db(r.gain));
        self.lblGainValue.set_text(ui, format_gain(r.gain));
        self.btnMute.set_checked(ui, r.mute);
        self.btnMute.set_text(ui, if r.mute { "Mudo" } else { "Mutar" });

        let (state, color) = if !r.active {
            (format!("Inativo: {}", r.error.clone().unwrap_or_else(|| "um dos dispositivos está desconectado".into())), "danger")
        } else {
            match &stats {
                None => ("Iniciando…".to_string(), "text_muted"),
                Some(s) => match s.underruns + s.overruns + s.resyncs {
                    0 => ("Sem falhas".to_string(), "success"),
                    n => (format!("{n} falhas desde o início"), "warning"),
                },
            }
        };
        self.lblCableState.set_text(ui, format!("Estado: {state}"));
        self.lblCableState.set_color(ui, ColorRef::token(color));
        let live = stats.filter(|_| r.active);
        self.lblCableLatency.set_visible(ui, live.is_some());
        self.lblCableBuffer.set_visible(ui, live.is_some());
        self.lblCableDrift.set_visible(ui, live.is_some());
        if let Some(s) = live {
            self.lblCableLatency.set_text(ui, format!("Latência: ~{:.1} ms", s.latency_ms));
            self.lblCableBuffer.set_text(ui, format!("Buffer do cabo: {:.1} ms (alvo {:.1})", s.level_ms, s.target_ms));
            let sign = if s.drift_ppm >= 0.0 { "+" } else { "" };
            self.lblCableDrift.set_text(ui, format!("Correção de drift: {sign}{:.1} ppm", s.drift_ppm));
        }
    }

    fn fill_device(&mut self, ui: &mut Ui, d: &Device) {
        let pair = self.pair_of(&d.id).map(|p| (p.pair, p.name.clone()));
        self.lblDevName.set_text(ui, d.name.clone());
        let kind = if d.loopback {
            "Loopback (entrada)"
        } else if d.kind == "output" {
            "Saída"
        } else {
            "Entrada"
        };
        let mut meta = kind.to_string();
        if let Some(n) = &d.node {
            meta.push_str(&format!(" · no computador {n}"));
        }
        if d.is_default {
            meta.push_str(" · padrão do sistema");
        }
        if !d.available {
            meta.push_str(" · desconectado");
        }
        self.lblDevMeta.set_text(ui, meta);

        // Par virtual: nome e remoção. Os virtuais não têm modo nem período (andam em blocos
        // de 2 ms).
        self.pnlPair.set_visible(ui, pair.is_some());
        self.pnlMode.set_visible(ui, pair.is_none());
        self.pnlPeriod.set_visible(ui, pair.is_none());
        if let Some((number, name)) = &pair {
            self.lblPairTitle.set_text(ui, format!("Par virtual {}", number + 1));
            if self.form.focused(ui) != "edPairName" {
                self.edPairName.set_text(ui, name.clone());
            }
        }

        let exclusive = d.mode == "exclusive";
        self.segMode.set_item_index(ui, if exclusive { 1 } else { 0 });
        let (hint, color) = if exclusive && d.is_default && d.kind == "output" {
            ("Esta é a saída padrão do Windows: com um cabo ligado em exclusivo, o som dos outros programas para. Leve o cabo do Windows para outra saída antes.", "warning")
        } else if exclusive {
            ("Menor latência, mas nenhum outro programa consegue usar este dispositivo enquanto o cabo estiver ligado.", "warning")
        } else if d.loopback {
            ("Loopback só funciona em modo compartilhado.", "text_muted")
        } else {
            ("Outros programas continuam usando o dispositivo normalmente.", "text_muted")
        };
        self.lblModeHint.set_text(ui, hint);
        self.lblModeHint.set_color(ui, ColorRef::token(color));

        let auto = if exclusive { "Automático (5 ms)" } else { "Automático (menor do Windows)" };
        let mut items = vec![auto.to_string()];
        items.extend(PERIODS.iter().map(|p| format!("{p} ms")));
        self.cbPeriod.set_items(ui, &items);
        let index = d.period_ms.and_then(|p| PERIODS.iter().position(|x| (x - p).abs() < 0.01)).map_or(0, |i| i as i64 + 1);
        self.cbPeriod.set_item_index(ui, index);

        match &d.stream {
            Some(s) => {
                self.lblRunning.set_text(ui, format!("Rodando agora: {:.2} ms\n{}", s.period_ms, s.format));
                self.lblRunning.set_color(ui, ColorRef::token("success"));
            }
            None => {
                self.lblRunning.set_text(ui, "Sem cabos ligados: o dispositivo não está aberto.");
                self.lblRunning.set_color(ui, ColorRef::token("text_muted"));
            }
        }

        self.nbDelay.set_value(ui, d.delay_ms as f64);
        self.tbDelay.set_value(ui, d.delay_ms.min(500) as f64);
        self.lblDelayHint.set_text(ui, if d.kind == "output" { "Atrasa tudo o que toca nesta saída." } else { "Atrasa esta entrada em todos os cabos dela." });
        if self.form.focused(ui) != "mmDescription" {
            self.mmDescription.set_text(ui, d.description.clone());
        }
        self.lblDevId.set_text(ui, format!("ID {}", d.id));
        self.lblDevId.set_hint(ui, d.id.clone());
    }
}
