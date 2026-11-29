//! O que a IDE do Aylis refaz a cada "Gerar código" (não edite): o acesso tipado aos
//! componentes, a struct de cada form e o registro. O código dos forms é seu, em
//! `src/forms/`.

use aylis::prelude::Ui;

pub mod components;
pub use components::*;

#[path = "../src/forms/main.rs"]
pub mod main;

/// Registra as classes dos forms (cada form aberto ganha a instância dele), os handlers e
/// as classes dos pacotes de código.
pub fn register(ui: &mut Ui) {
    ui.register_form_class("frmMain", FrmMain::bind);
    ui.register_handler("frmMain.frmMain_show", aylis::prelude::instances::form_handler(FrmMain::frmMain_show));
    ui.register_handler("frmMain.frmMain_close_query", aylis::prelude::instances::form_handler(FrmMain::frmMain_close_query));
    ui.register_handler("frmMain.trayMain_click", aylis::prelude::instances::form_handler(FrmMain::trayMain_click));
    ui.register_handler("frmMain.miOpen_click", aylis::prelude::instances::form_handler(FrmMain::miOpen_click));
    ui.register_handler("frmMain.miQuit_click", aylis::prelude::instances::form_handler(FrmMain::miQuit_click));
    ui.register_handler("frmMain.btnFirewallCheck_click", aylis::prelude::instances::form_handler(FrmMain::btnFirewallCheck_click));
    ui.register_handler("frmMain.btnFirewallAllow_click", aylis::prelude::instances::form_handler(FrmMain::btnFirewallAllow_click));
    ui.register_handler("frmMain.cardController_click", aylis::prelude::instances::form_handler(FrmMain::cardController_click));
    ui.register_handler("frmMain.cardParticipant_click", aylis::prelude::instances::form_handler(FrmMain::cardParticipant_click));
    ui.register_handler("frmMain.btnSwitchRole_click", aylis::prelude::instances::form_handler(FrmMain::btnSwitchRole_click));
    ui.register_handler("frmMain.btnRefresh_click", aylis::prelude::instances::form_handler(FrmMain::btnRefresh_click));
    ui.register_handler("frmMain.btnLoopbacks_change", aylis::prelude::instances::form_handler(FrmMain::btnLoopbacks_change));
    ui.register_handler("frmMain.btnSync_click", aylis::prelude::instances::form_handler(FrmMain::btnSync_click));
    ui.register_handler("frmMain.btnAddPair_click", aylis::prelude::instances::form_handler(FrmMain::btnAddPair_click));
    ui.register_handler("frmMain.tbGain_change", aylis::prelude::instances::form_handler(FrmMain::tbGain_change));
    ui.register_handler("frmMain.btnZeroDb_click", aylis::prelude::instances::form_handler(FrmMain::btnZeroDb_click));
    ui.register_handler("frmMain.btnMute_change", aylis::prelude::instances::form_handler(FrmMain::btnMute_change));
    ui.register_handler("frmMain.btnRemoveCable_click", aylis::prelude::instances::form_handler(FrmMain::btnRemoveCable_click));
    ui.register_handler("frmMain.edPairName_exit", aylis::prelude::instances::form_handler(FrmMain::edPairName_exit));
    ui.register_handler("frmMain.btnRemovePair_click", aylis::prelude::instances::form_handler(FrmMain::btnRemovePair_click));
    ui.register_handler("frmMain.segMode_change", aylis::prelude::instances::form_handler(FrmMain::segMode_change));
    ui.register_handler("frmMain.cbPeriod_change", aylis::prelude::instances::form_handler(FrmMain::cbPeriod_change));
    ui.register_handler("frmMain.nbDelay_change", aylis::prelude::instances::form_handler(FrmMain::nbDelay_change));
    ui.register_handler("frmMain.tbDelay_change", aylis::prelude::instances::form_handler(FrmMain::tbDelay_change));
    ui.register_handler("frmMain.mmDescription_exit", aylis::prelude::instances::form_handler(FrmMain::mmDescription_exit));
    ui.register_handler("frmMain.btnSyncStart_click", aylis::prelude::instances::form_handler(FrmMain::btnSyncStart_click));
    ui.register_handler("frmMain.btnSyncStop_click", aylis::prelude::instances::form_handler(FrmMain::btnSyncStop_click));
    ui.register_handler("frmMain.btnSyncApply_click", aylis::prelude::instances::form_handler(FrmMain::btnSyncApply_click));
    ui.register_handler("frmMain.btnSyncClose_click", aylis::prelude::instances::form_handler(FrmMain::btnSyncClose_click));
    ui.register_handler("frmMain.ngRoutes_node_click", aylis::prelude::instances::form_handler(FrmMain::ngRoutes_node_click));
    ui.register_handler("frmMain.ngRoutes_node_moved", aylis::prelude::instances::form_handler(FrmMain::ngRoutes_node_moved));
    ui.register_handler("frmMain.ngRoutes_cable_click", aylis::prelude::instances::form_handler(FrmMain::ngRoutes_cable_click));
    ui.register_handler("frmMain.ngRoutes_cable_delete", aylis::prelude::instances::form_handler(FrmMain::ngRoutes_cable_delete));
    ui.register_handler("frmMain.ngRoutes_connect", aylis::prelude::instances::form_handler(FrmMain::ngRoutes_connect));
    ui.register_handler("frmMain.ngRoutes_pane_click", aylis::prelude::instances::form_handler(FrmMain::ngRoutes_pane_click));
    ui.register_handler("frmMain.btnPartSwitchRole_click", aylis::prelude::instances::form_handler(FrmMain::btnPartSwitchRole_click));
    ui.register_handler("frmMain.btnAuto_click", aylis::prelude::instances::form_handler(FrmMain::btnAuto_click));
    ui.register_handler("frmMain.btnConnect_click", aylis::prelude::instances::form_handler(FrmMain::btnConnect_click));
    ui.register_handler("frmMain.edAddress_key_down", aylis::prelude::instances::form_handler(FrmMain::edAddress_key_down));
    ui.register_handler("frmMain.lstDevices_bind", aylis::prelude::instances::form_handler(FrmMain::lstDevices_bind));
}
