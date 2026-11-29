//! Os eventos do form frmMain: o código é seu. A IDE só acrescenta, no fim do `impl`,
//! os handlers novos (os componentes e o registro ficam em `generated/`).
//!
//! O form tem as três telas do app, desenhadas nele e trocadas pela visibilidade: a escolha do
//! papel (`pnlRoles`), o controlador (`pnlController`, com o canvas e os painéis do cabo e do
//! dispositivo) e o participante (`pnlParticipant`). Os handlers daqui são curtos: o que cada
//! tela faz está em [`crate::controller`] e [`crate::participant`].

use std::collections::HashMap;

#[allow(unused_imports)]
use aylis::prelude::*;
use audioroute_control::{Device, Route, RouteStats};
use audioroute_virtual::PairView;

use crate::backend::{self, Role};
use crate::generated::FrmMain;
use crate::monitor::{self, Update};
use crate::{firewall, participant::Row};

/// O que está escolhido no canvas (o painel da direita mostra).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Selection {
    #[default]
    None,
    Device(String),
    /// O id do cabo (`origem->destino`).
    Cable(String),
}

/// O estado do form: cada janela aberta dele tem o seu (`self.data`).
pub struct Data {
    // ---- controlador ----
    pub(crate) devices: Vec<Device>,
    pub(crate) routes: Vec<Route>,
    /// As estatísticas de cada cabo ligado, pelo id do cabo.
    pub(crate) stats: HashMap<String, RouteStats>,
    /// Os pares virtuais do driver; `None` sem o driver.
    pub(crate) pairs: Option<Vec<PairView>>,
    /// As posições dos nós (salvas em layout.json).
    pub(crate) layout: HashMap<String, (f32, f32)>,
    pub(crate) selection: Selection,
    pub(crate) show_loopbacks: bool,
    /// O canvas já enquadrou os dispositivos uma vez.
    pub(crate) fitted: bool,
    /// O código está preenchendo o painel: os `on_change` que isso dispara não são do usuário.
    pub(crate) filling: bool,
    /// O painel "Sincronizar pelo microfone".
    pub(crate) sync: crate::sync::SyncPanel,
    // ---- participante ----
    pub(crate) rows: std::rc::Rc<std::cell::RefCell<Vec<Row>>>,
    pub(crate) levels: HashMap<String, f32>,
    /// O endereço salvo já foi para o campo (depois, o campo é do usuário).
    pub(crate) address_loaded: bool,
    // ---- janela ----
    pub(crate) monitor_started: bool,
    /// "Sair" do menu da bandeja: fechar a janela encerra o app em vez de esconder.
    pub(crate) quitting: bool,
    /// O aviso "continua na bandeja" já apareceu.
    pub(crate) tray_hint_shown: bool,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            devices: Vec::new(),
            routes: Vec::new(),
            stats: HashMap::new(),
            pairs: None,
            layout: HashMap::new(),
            selection: Selection::None,
            show_loopbacks: true,
            fitted: false,
            filling: false,
            sync: Default::default(),
            rows: Default::default(),
            levels: HashMap::new(),
            address_loaded: false,
            monitor_started: false,
            quitting: false,
            tray_hint_shown: false,
        }
    }
}

/// Roda `f` com o frmMain aberto (do `Poster` e do fim de um `ui.background`).
pub(crate) fn with_main(ui: &mut Ui, f: impl FnOnce(&mut FrmMain, &mut Ui) + 'static) {
    if let Some(form) = ui.find_path("frmMain") {
        ui.with_form::<FrmMain>(form, f);
    }
}

/// O que o monitor manda (na tela, pela fila).
fn deliver(ui: &mut Ui, update: Update) {
    with_main(ui, move |frm, ui| frm.on_update(ui, update));
}

#[allow(non_snake_case)]
impl FrmMain {
    /// Uma mensagem para o usuário, no rodapé.
    pub(crate) fn message(&self, ui: &mut Ui, text: impl Into<String>) {
        if let Some(bar) = ui.get_mut::<aylis::controls::Snackbar>(self.sbMessage.id) {
            bar.show(text);
        }
    }

    /// Roda `work` numa thread (abrir um dispositivo leva alguns ms e não pode travar a tela)
    /// e `done` na tela com o resultado.
    pub(crate) fn run<T: Send + 'static>(
        &self,
        ui: &mut Ui,
        work: impl FnOnce() -> T + Send + 'static,
        done: impl FnOnce(&mut FrmMain, &mut Ui, T) + Send + 'static,
    ) {
        ui.background(self.form.id, work, move |ui, value| with_main(ui, move |frm, ui| done(frm, ui, value)));
    }

    fn on_update(&mut self, ui: &mut Ui, update: Update) {
        match (backend::role(), update) {
            (Some(Role::Controller), Update::Levels(levels)) => self.controller_levels(ui, &levels),
            (Some(Role::Controller), Update::Stats(stats)) => self.controller_stats(ui, stats),
            (Some(Role::Controller), Update::Network(net)) => self.controller_network(ui, &net),
            (Some(Role::Controller), Update::Changed) => self.reload(ui),
            (Some(Role::Participant), Update::Levels(levels)) => self.participant_levels(ui, levels),
            (Some(Role::Participant), Update::Network(net)) => self.participant_network(ui, &net),
            _ => {}
        }
    }

    // ---- papel ----

    fn choose_role(&mut self, ui: &mut Ui, role: Role) {
        self.cardController.set_enabled(ui, false);
        self.cardParticipant.set_enabled(ui, false);
        self.lblControllerBusy.set_visible(ui, role == Role::Controller);
        self.lblRolesError.set_text(ui, "");
        self.run(ui, move || backend::set_role(role), move |frm, ui, result| {
            frm.cardController.set_enabled(ui, true);
            frm.cardParticipant.set_enabled(ui, true);
            frm.lblControllerBusy.set_visible(ui, false);
            match result {
                Ok(()) => frm.enter_role(ui, role),
                Err(e) => frm.lblRolesError.set_text(ui, e),
            }
        });
    }

    fn enter_role(&mut self, ui: &mut Ui, role: Role) {
        self.pnlRoles.set_visible(ui, false);
        self.pnlController.set_visible(ui, role == Role::Controller);
        self.pnlParticipant.set_visible(ui, role == Role::Participant);
        match role {
            Role::Controller => self.controller_start(ui),
            Role::Participant => self.participant_start(ui),
        }
        self.check_firewall(ui);
    }

    /// Desliga o áudio e volta para a tela inicial.
    fn switch_role(&mut self, ui: &mut Ui) {
        self.sync_stop();
        self.data.sync.open = false;
        self.run(ui, backend::reset, |frm, ui, ()| {
            frm.data.selection = Selection::None;
            frm.data.fitted = false;
            frm.pnlController.set_visible(ui, false);
            frm.pnlParticipant.set_visible(ui, false);
            frm.pnlFirewall.set_visible(ui, false);
            frm.pnlRoles.set_visible(ui, true);
        });
    }

    // ---- firewall ----

    fn check_firewall(&mut self, ui: &mut Ui) {
        self.run(ui, firewall::status, |frm, ui, status| frm.show_firewall(ui, &status));
    }

    /// O aviso aparece só quando o firewall está barrando o audioroute na rede atual.
    fn show_firewall(&mut self, ui: &mut Ui, status: &firewall::FirewallStatus) {
        let problem = status.problem.as_deref().filter(|_| !status.ok);
        self.pnlFirewall.set_visible(ui, problem.is_some() && backend::role().is_some());
        if let Some(p) = problem {
            let consequence = match backend::role() {
                Some(Role::Participant) => "O controlador não vai conseguir mandar o áudio para este computador.",
                _ => "Os outros computadores não vão conseguir se conectar a este.",
            };
            self.lblFirewall.set_text(ui, format!("Firewall do Windows: {p}. {consequence}"));
        }
    }

    // ---- janela ----

    fn show_window(&mut self, ui: &mut Ui) {
        ui.window_command(self.form.id, WindowCommand::Show);
        monitor::set_visible(true);
    }
}

// Os handlers têm o nome do componente (`btnSalvar_click`).
#[allow(non_snake_case)]
impl FrmMain {
    pub fn frmMain_show(&mut self, ui: &mut Ui, _sender: crate::generated::Form) {
        if !self.data.monitor_started {
            self.data.monitor_started = true;
            monitor::start(ui.poster(), deliver);
        }
    }

    /// `on_close_query`: o [X] e o Alt+F4 escondem na bandeja (o áudio continua); só o "Sair"
    /// do menu da bandeja fecha de verdade.
    pub fn frmMain_close_query(&mut self, ui: &mut Ui, _sender: ComponentId, _args: &EventArgs) -> Result<(), String> {
        if self.data.quitting {
            backend::reset();
            return Ok(());
        }
        ui.reply("can_close", false);
        ui.window_command(self.form.id, WindowCommand::Hide);
        monitor::set_visible(false);
        if !self.data.tray_hint_shown {
            self.data.tray_hint_shown = true;
            let _ = self.trayMain.show_balloon(
                ui,
                "audioroute",
                "Continua roteando o áudio aqui na bandeja. Para fechar, clique com o botão direito e escolha Sair.",
            );
        }
        Ok(())
    }

    pub fn trayMain_click(&mut self, ui: &mut Ui, _sender: crate::generated::TrayIcon) {
        self.show_window(ui);
    }

    pub fn miOpen_click(&mut self, ui: &mut Ui, _sender: crate::generated::MenuItem) {
        self.show_window(ui);
    }

    pub fn miQuit_click(&mut self, ui: &mut Ui, _sender: crate::generated::MenuItem) {
        self.data.quitting = true;
        ui.window_command(self.form.id, WindowCommand::Close);
    }

    pub fn btnFirewallCheck_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.check_firewall(ui);
    }

    /// Libera no firewall (o Windows pede a confirmação de administrador).
    pub fn btnFirewallAllow_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.btnFirewallAllow.set_enabled(ui, false);
        self.btnFirewallAllow.set_text(ui, "Aguardando o Windows…");
        self.run(ui, firewall::allow, |frm, ui, result| {
            frm.btnFirewallAllow.set_enabled(ui, true);
            frm.btnFirewallAllow.set_text(ui, "Liberar no firewall");
            match result {
                Ok(status) => frm.show_firewall(ui, &status),
                Err(e) => frm.message(ui, e),
            }
        });
    }

    pub fn cardController_click(&mut self, ui: &mut Ui, _sender: crate::generated::Card) {
        self.choose_role(ui, Role::Controller);
    }

    pub fn cardParticipant_click(&mut self, ui: &mut Ui, _sender: crate::generated::Card) {
        self.choose_role(ui, Role::Participant);
    }

    pub fn btnSwitchRole_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        aylis::controls::MessageDialog::execute_then(ui, self.dlgSwitchRole.id, |ui, result| {
            if result == ModalResult::Yes {
                with_main(ui, |frm, ui| frm.switch_role(ui));
            }
        });
    }

    pub fn btnRefresh_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.act(ui, backend::refresh);
    }

    pub fn btnLoopbacks_change(&mut self, ui: &mut Ui, _sender: crate::generated::Button, value: bool) {
        self.data.show_loopbacks = value;
        self.render_graph(ui);
    }

    pub fn btnAddPair_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.dlgNewPair.set_value(ui, "");
        let dialog = self.dlgNewPair;
        aylis::controls::MessageDialog::execute_then(ui, dialog.id, move |ui, result| {
            let name = dialog.value(ui).trim().to_string();
            if result == ModalResult::Ok && !name.is_empty() {
                with_main(ui, move |frm, ui| frm.act_warn(ui, move || backend::virtual_add(&name)));
            }
        });
    }

    pub fn tbGain_change(&mut self, ui: &mut Ui, _sender: crate::generated::TrackBar, value: f64) {
        if !self.data.filling {
            self.cable_gain(ui, value);
        }
    }

    pub fn btnZeroDb_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.cable_gain(ui, 0.0);
        self.render_side(ui);
    }

    pub fn btnMute_change(&mut self, ui: &mut Ui, _sender: crate::generated::Button, value: bool) {
        if !self.data.filling {
            self.cable_mute(ui, value);
        }
    }

    pub fn btnRemoveCable_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.remove_selected_cable(ui);
    }

    pub fn edPairName_exit(&mut self, ui: &mut Ui, _sender: crate::generated::Edit) {
        self.rename_selected_pair(ui);
    }

    pub fn btnRemovePair_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        let Some(pair) = self.selected_pair().map(|p| p.pair) else { return };
        aylis::controls::MessageDialog::execute_then(ui, self.dlgRemovePair.id, move |ui, result| {
            if result == ModalResult::Yes {
                with_main(ui, move |frm, ui| {
                    frm.data.selection = Selection::None;
                    frm.act_warn(ui, move || backend::virtual_remove(pair));
                });
            }
        });
    }

    pub fn segMode_change(&mut self, ui: &mut Ui, _sender: crate::generated::SegmentedControl, value: i64) {
        if !self.data.filling {
            self.device_mode(ui, value);
        }
    }

    pub fn cbPeriod_change(&mut self, ui: &mut Ui, _sender: crate::generated::ComboBox, _value: String) {
        if !self.data.filling {
            let index = self.cbPeriod.item_index(ui);
            self.device_period(ui, index);
        }
    }

    pub fn nbDelay_change(&mut self, ui: &mut Ui, _sender: crate::generated::NumberBox, value: f64) {
        if !self.data.filling {
            self.device_delay(ui, value);
        }
    }

    pub fn tbDelay_change(&mut self, ui: &mut Ui, _sender: crate::generated::TrackBar, value: f64) {
        if !self.data.filling {
            self.device_delay(ui, value);
        }
    }

    pub fn mmDescription_exit(&mut self, ui: &mut Ui, _sender: crate::generated::Memo) {
        self.device_description(ui);
    }

    pub fn ngRoutes_node_click(&mut self, ui: &mut Ui, _sender: crate::generated::NodeGraph, value: String) {
        self.node_click(ui, value);
    }

    pub fn ngRoutes_node_moved(&mut self, ui: &mut Ui, _sender: crate::generated::NodeGraph, value: String) {
        self.node_moved(ui, &value);
    }

    pub fn ngRoutes_cable_click(&mut self, ui: &mut Ui, _sender: crate::generated::NodeGraph, value: String) {
        self.cable_click(ui, value);
    }

    pub fn ngRoutes_cable_delete(&mut self, ui: &mut Ui, _sender: crate::generated::NodeGraph, value: String) {
        self.cable_deleted(ui, &value);
    }

    pub fn ngRoutes_connect(&mut self, ui: &mut Ui, _sender: crate::generated::NodeGraph, value: String) {
        self.cable_created(ui, &value);
    }

    pub fn ngRoutes_pane_click(&mut self, ui: &mut Ui, _sender: crate::generated::NodeGraph) {
        self.select(ui, Selection::None);
    }

    pub fn btnPartSwitchRole_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.switch_role(ui);
    }

    pub fn btnAuto_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.edAddress.set_text(ui, "");
        self.set_controller_address(ui);
    }

    pub fn btnConnect_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.set_controller_address(ui);
    }

    /// `on_key_down`: Enter no campo conecta.
    pub fn edAddress_key_down(&mut self, ui: &mut Ui, _sender: crate::generated::Edit, value: aylis::prelude::KeyEvent) -> Result<(), String> {
        if value.key == Key::Enter {
            self.set_controller_address(ui);
        }
        Ok(())
    }

    pub fn lstDevices_bind(&mut self, ui: &mut Ui, _sender: crate::generated::VirtualList, value: i64) {
        self.bind_device_row(ui, value as usize);
    }

    // ---- sincronismo pelo microfone ----

    pub fn btnSync_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.sync_open(ui);
    }

    pub fn btnSyncStart_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.sync_start(ui);
    }

    pub fn btnSyncStop_click(&mut self, _ui: &mut Ui, _sender: crate::generated::Button) {
        self.sync_stop();
    }

    pub fn btnSyncApply_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.sync_apply(ui);
    }

    pub fn btnSyncClose_click(&mut self, ui: &mut Ui, _sender: crate::generated::Button) {
        self.sync_close(ui);
    }

}