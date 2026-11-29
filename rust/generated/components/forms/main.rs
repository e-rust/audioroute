
/// O form frmMain: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmMain {
    pub form: Form,
    pub trayMain: TrayIcon,
    pub pmTray: PopupMenu,
    pub miOpen: MenuItem,
    pub miQuit: MenuItem,
    pub dlgSwitchRole: MessageDialog,
    pub dlgNewPair: MessageDialog,
    pub dlgRemovePair: MessageDialog,
    pub pnlFirewall: Panel,
    pub icnFirewall: Icon,
    pub btnFirewallCheck: Button,
    pub btnFirewallAllow: Button,
    pub lblFirewall: Label,
    pub pnlRoles: Layout,
    pub pnlRolesBox: Layout,
    pub lblRolesTitle: Label,
    pub lblRolesSubtitle: Label,
    pub pnlRoleCards: Layout,
    pub cardController: Card,
    pub icnController: Icon,
    pub lblControllerTitle: Label,
    pub lblControllerText: Label,
    pub lblControllerBusy: Label,
    pub cardParticipant: Card,
    pub icnParticipant: Icon,
    pub lblParticipantTitle: Label,
    pub lblParticipantText: Label,
    pub lblParticipantNote: Label,
    pub lblRolesError: Label,
    pub pnlController: Layout,
    pub pnlToolbar: Panel,
    pub lblToolbarTitle: Label,
    pub lblToolbarRole: Label,
    pub btnSwitchRole: Button,
    pub btnRefresh: Button,
    pub btnLoopbacks: Button,
    pub btnSync: Button,
    pub btnAddPair: Button,
    pub lblNetwork: Label,
    pub pnlSide: Panel,
    pub sbxCable: ScrollBox,
    pub lblCableHeader: Label,
    pub lblCablePath: Label,
    pub pnlGainCaption: Layout,
    pub lblGainValue: Label,
    pub lblGainCaption: Label,
    pub tbGain: TrackBar,
    pub pnlGainButtons: Layout,
    pub btnZeroDb: Button,
    pub btnMute: Button,
    pub divCable: Divider,
    pub lblCableState: Label,
    pub lblCableLatency: Label,
    pub lblCableBuffer: Label,
    pub lblCableDrift: Label,
    pub btnRemoveCable: Button,
    pub lblCableHint: Label,
    pub sbxDevice: ScrollBox,
    pub lblDeviceHeader: Label,
    pub lblDevName: Label,
    pub lblDevMeta: Label,
    pub pnlPair: Layout,
    pub lblPairTitle: Label,
    pub edPairName: Edit,
    pub lblPairHint: Label,
    pub btnRemovePair: Button,
    pub pnlMode: Layout,
    pub lblModeCaption: Label,
    pub segMode: SegmentedControl,
    pub lblModeHint: Label,
    pub pnlPeriod: Layout,
    pub lblPeriodCaption: Label,
    pub cbPeriod: ComboBox,
    pub lblPeriodHint: Label,
    pub lblRunning: Label,
    pub lblDelayCaption: Label,
    pub pnlDelay: Layout,
    pub nbDelay: NumberBox,
    pub tbDelay: TrackBar,
    pub lblDelayHint: Label,
    pub lblDescCaption: Label,
    pub mmDescription: Memo,
    pub lblDevId: Label,
    pub sbxSync: ScrollBox,
    pub lblSyncHeader: Label,
    pub lblSyncIntro: Label,
    pub lblSyncMicCaption: Label,
    pub cbSyncMic: ComboBox,
    pub lblSyncOutputsCaption: Label,
    pub lbSyncOutputs: ListBox,
    pub lblSyncOutputsHint: Label,
    pub pnlSyncButtons: Layout,
    pub btnSyncStart: Button,
    pub btnSyncStop: Button,
    pub pbSync: ProgressBar,
    pub lblSyncStatus: Label,
    pub lvSyncResults: ListView,
    pub pnlSyncApply: Layout,
    pub btnSyncApply: Button,
    pub btnSyncClose: Button,
    pub ngRoutes: NodeGraph,
    pub pnlParticipant: Layout,
    pub pnlPartHeader: Layout,
    pub lblPartTitle: Label,
    pub btnPartSwitchRole: Button,
    pub lblPartStatus: Label,
    pub lblAddressCaption: Label,
    pub pnlAddress: Layout,
    pub btnAuto: Button,
    pub btnConnect: Button,
    pub edAddress: Edit,
    pub lblAddressHint: Label,
    pub lblNetError: Label,
    pub lblPartNote: Label,
    pub lstDevices: VirtualList,
    pub pnlSectionRow: Layout,
    pub icnSection: Icon,
    pub lblSection: Label,
    pub pnlDeviceRow: Layout,
    pub lblDeviceName: Label,
    pub lblDeviceDefault: Label,
    pub lmDevice: LevelMeter,
    pub sbMessage: Snackbar,
    pub data: super::main::Data,
}

/// Os componentes do frmMain sem o estado, para o código fora dos handlers
/// (`FrmMain::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmMainComponents {
    pub form: Form,
    pub trayMain: TrayIcon,
    pub pmTray: PopupMenu,
    pub miOpen: MenuItem,
    pub miQuit: MenuItem,
    pub dlgSwitchRole: MessageDialog,
    pub dlgNewPair: MessageDialog,
    pub dlgRemovePair: MessageDialog,
    pub pnlFirewall: Panel,
    pub icnFirewall: Icon,
    pub btnFirewallCheck: Button,
    pub btnFirewallAllow: Button,
    pub lblFirewall: Label,
    pub pnlRoles: Layout,
    pub pnlRolesBox: Layout,
    pub lblRolesTitle: Label,
    pub lblRolesSubtitle: Label,
    pub pnlRoleCards: Layout,
    pub cardController: Card,
    pub icnController: Icon,
    pub lblControllerTitle: Label,
    pub lblControllerText: Label,
    pub lblControllerBusy: Label,
    pub cardParticipant: Card,
    pub icnParticipant: Icon,
    pub lblParticipantTitle: Label,
    pub lblParticipantText: Label,
    pub lblParticipantNote: Label,
    pub lblRolesError: Label,
    pub pnlController: Layout,
    pub pnlToolbar: Panel,
    pub lblToolbarTitle: Label,
    pub lblToolbarRole: Label,
    pub btnSwitchRole: Button,
    pub btnRefresh: Button,
    pub btnLoopbacks: Button,
    pub btnSync: Button,
    pub btnAddPair: Button,
    pub lblNetwork: Label,
    pub pnlSide: Panel,
    pub sbxCable: ScrollBox,
    pub lblCableHeader: Label,
    pub lblCablePath: Label,
    pub pnlGainCaption: Layout,
    pub lblGainValue: Label,
    pub lblGainCaption: Label,
    pub tbGain: TrackBar,
    pub pnlGainButtons: Layout,
    pub btnZeroDb: Button,
    pub btnMute: Button,
    pub divCable: Divider,
    pub lblCableState: Label,
    pub lblCableLatency: Label,
    pub lblCableBuffer: Label,
    pub lblCableDrift: Label,
    pub btnRemoveCable: Button,
    pub lblCableHint: Label,
    pub sbxDevice: ScrollBox,
    pub lblDeviceHeader: Label,
    pub lblDevName: Label,
    pub lblDevMeta: Label,
    pub pnlPair: Layout,
    pub lblPairTitle: Label,
    pub edPairName: Edit,
    pub lblPairHint: Label,
    pub btnRemovePair: Button,
    pub pnlMode: Layout,
    pub lblModeCaption: Label,
    pub segMode: SegmentedControl,
    pub lblModeHint: Label,
    pub pnlPeriod: Layout,
    pub lblPeriodCaption: Label,
    pub cbPeriod: ComboBox,
    pub lblPeriodHint: Label,
    pub lblRunning: Label,
    pub lblDelayCaption: Label,
    pub pnlDelay: Layout,
    pub nbDelay: NumberBox,
    pub tbDelay: TrackBar,
    pub lblDelayHint: Label,
    pub lblDescCaption: Label,
    pub mmDescription: Memo,
    pub lblDevId: Label,
    pub sbxSync: ScrollBox,
    pub lblSyncHeader: Label,
    pub lblSyncIntro: Label,
    pub lblSyncMicCaption: Label,
    pub cbSyncMic: ComboBox,
    pub lblSyncOutputsCaption: Label,
    pub lbSyncOutputs: ListBox,
    pub lblSyncOutputsHint: Label,
    pub pnlSyncButtons: Layout,
    pub btnSyncStart: Button,
    pub btnSyncStop: Button,
    pub pbSync: ProgressBar,
    pub lblSyncStatus: Label,
    pub lvSyncResults: ListView,
    pub pnlSyncApply: Layout,
    pub btnSyncApply: Button,
    pub btnSyncClose: Button,
    pub ngRoutes: NodeGraph,
    pub pnlParticipant: Layout,
    pub pnlPartHeader: Layout,
    pub lblPartTitle: Label,
    pub btnPartSwitchRole: Button,
    pub lblPartStatus: Label,
    pub lblAddressCaption: Label,
    pub pnlAddress: Layout,
    pub btnAuto: Button,
    pub btnConnect: Button,
    pub edAddress: Edit,
    pub lblAddressHint: Label,
    pub lblNetError: Label,
    pub lblPartNote: Label,
    pub lstDevices: VirtualList,
    pub pnlSectionRow: Layout,
    pub icnSection: Icon,
    pub lblSection: Label,
    pub pnlDeviceRow: Layout,
    pub lblDeviceName: Label,
    pub lblDeviceDefault: Label,
    pub lmDevice: LevelMeter,
    pub sbMessage: Snackbar,
}

/// Uma linha do `lstDevices` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmMainLstDevicesPnlSectionRowRow {
    pub index: usize,
    pub pnlSectionRow: Layout,
    pub icnSection: Icon,
    pub lblSection: Label,
}

/// Uma linha do `lstDevices` (as cópias das peças do modelo na linha do item `index`).
#[derive(Clone, Copy, Debug)]
pub struct FrmMainLstDevicesPnlDeviceRowRow {
    pub index: usize,
    pub pnlDeviceRow: Layout,
    pub lblDeviceName: Label,
    pub lblDeviceDefault: Label,
    pub lmDevice: LevelMeter,
}

impl FrmMainComponents {
    /// A linha do item `index` do `lstDevices` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela ou com outro modelo.
    pub fn lstDevices_pnlSectionRow(&self, ui: &Ui, index: usize) -> Option<FrmMainLstDevicesPnlSectionRowRow> {
        Some(FrmMainLstDevicesPnlSectionRowRow {
            index,
            pnlSectionRow: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.pnlSectionRow.id)? },
            icnSection: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.icnSection.id)? },
            lblSection: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.lblSection.id)? },
        })
    }

    /// A linha do `lstDevices` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstDevices_pnlSectionRow_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmMainLstDevicesPnlSectionRowRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstDevices.id, component)?;
        self.lstDevices_pnlSectionRow(ui, index)
    }

    /// A linha do item `index` do `lstDevices` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela ou com outro modelo.
    pub fn lstDevices_pnlDeviceRow(&self, ui: &Ui, index: usize) -> Option<FrmMainLstDevicesPnlDeviceRowRow> {
        Some(FrmMainLstDevicesPnlDeviceRowRow {
            index,
            pnlDeviceRow: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.pnlDeviceRow.id)? },
            lblDeviceName: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.lblDeviceName.id)? },
            lblDeviceDefault: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.lblDeviceDefault.id)? },
            lmDevice: LevelMeter { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.lmDevice.id)? },
        })
    }

    /// A linha do `lstDevices` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstDevices_pnlDeviceRow_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmMainLstDevicesPnlDeviceRowRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstDevices.id, component)?;
        self.lstDevices_pnlDeviceRow(ui, index)
    }

}

impl std::ops::Deref for FrmMain {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmMain {
    /// A linha do item `index` do `lstDevices` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela ou com outro modelo.
    pub fn lstDevices_pnlSectionRow(&self, ui: &Ui, index: usize) -> Option<FrmMainLstDevicesPnlSectionRowRow> {
        Some(FrmMainLstDevicesPnlSectionRowRow {
            index,
            pnlSectionRow: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.pnlSectionRow.id)? },
            icnSection: Icon { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.icnSection.id)? },
            lblSection: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.lblSection.id)? },
        })
    }

    /// A linha do `lstDevices` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstDevices_pnlSectionRow_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmMainLstDevicesPnlSectionRowRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstDevices.id, component)?;
        self.lstDevices_pnlSectionRow(ui, index)
    }

    /// A linha do item `index` do `lstDevices` (no `on_bind`, as peças daquele item); `None`
    /// fora da tela ou com outro modelo.
    pub fn lstDevices_pnlDeviceRow(&self, ui: &Ui, index: usize) -> Option<FrmMainLstDevicesPnlDeviceRowRow> {
        Some(FrmMainLstDevicesPnlDeviceRowRow {
            index,
            pnlDeviceRow: Layout { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.pnlDeviceRow.id)? },
            lblDeviceName: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.lblDeviceName.id)? },
            lblDeviceDefault: Label { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.lblDeviceDefault.id)? },
            lmDevice: LevelMeter { id: aylis::prelude::VirtualList::part(ui, self.lstDevices.id, index, self.lmDevice.id)? },
        })
    }

    /// A linha do `lstDevices` em que está `component` (quem disparou um clique dentro da linha).
    pub fn lstDevices_pnlDeviceRow_of(&self, ui: &Ui, component: ComponentId) -> Option<FrmMainLstDevicesPnlDeviceRowRow> {
        let index = aylis::prelude::VirtualList::index_of(ui, self.lstDevices.id, component)?;
        self.lstDevices_pnlDeviceRow(ui, index)
    }

    /// Monta a instância de um frmMain recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            trayMain: TrayIcon { id: handles::resolve(ui, root, "trayMain", "TrayIcon", &mut problems) },
            pmTray: PopupMenu { id: handles::resolve(ui, root, "pmTray", "PopupMenu", &mut problems) },
            miOpen: MenuItem { id: handles::resolve(ui, root, "miOpen", "MenuItem", &mut problems) },
            miQuit: MenuItem { id: handles::resolve(ui, root, "miQuit", "MenuItem", &mut problems) },
            dlgSwitchRole: MessageDialog { id: handles::resolve(ui, root, "dlgSwitchRole", "MessageDialog", &mut problems) },
            dlgNewPair: MessageDialog { id: handles::resolve(ui, root, "dlgNewPair", "MessageDialog", &mut problems) },
            dlgRemovePair: MessageDialog { id: handles::resolve(ui, root, "dlgRemovePair", "MessageDialog", &mut problems) },
            pnlFirewall: Panel { id: handles::resolve(ui, root, "pnlFirewall", "Panel", &mut problems) },
            icnFirewall: Icon { id: handles::resolve(ui, root, "icnFirewall", "Icon", &mut problems) },
            btnFirewallCheck: Button { id: handles::resolve(ui, root, "btnFirewallCheck", "Button", &mut problems) },
            btnFirewallAllow: Button { id: handles::resolve(ui, root, "btnFirewallAllow", "Button", &mut problems) },
            lblFirewall: Label { id: handles::resolve(ui, root, "lblFirewall", "Label", &mut problems) },
            pnlRoles: Layout { id: handles::resolve(ui, root, "pnlRoles", "Layout", &mut problems) },
            pnlRolesBox: Layout { id: handles::resolve(ui, root, "pnlRolesBox", "Layout", &mut problems) },
            lblRolesTitle: Label { id: handles::resolve(ui, root, "lblRolesTitle", "Label", &mut problems) },
            lblRolesSubtitle: Label { id: handles::resolve(ui, root, "lblRolesSubtitle", "Label", &mut problems) },
            pnlRoleCards: Layout { id: handles::resolve(ui, root, "pnlRoleCards", "Layout", &mut problems) },
            cardController: Card { id: handles::resolve(ui, root, "cardController", "Card", &mut problems) },
            icnController: Icon { id: handles::resolve(ui, root, "icnController", "Icon", &mut problems) },
            lblControllerTitle: Label { id: handles::resolve(ui, root, "lblControllerTitle", "Label", &mut problems) },
            lblControllerText: Label { id: handles::resolve(ui, root, "lblControllerText", "Label", &mut problems) },
            lblControllerBusy: Label { id: handles::resolve(ui, root, "lblControllerBusy", "Label", &mut problems) },
            cardParticipant: Card { id: handles::resolve(ui, root, "cardParticipant", "Card", &mut problems) },
            icnParticipant: Icon { id: handles::resolve(ui, root, "icnParticipant", "Icon", &mut problems) },
            lblParticipantTitle: Label { id: handles::resolve(ui, root, "lblParticipantTitle", "Label", &mut problems) },
            lblParticipantText: Label { id: handles::resolve(ui, root, "lblParticipantText", "Label", &mut problems) },
            lblParticipantNote: Label { id: handles::resolve(ui, root, "lblParticipantNote", "Label", &mut problems) },
            lblRolesError: Label { id: handles::resolve(ui, root, "lblRolesError", "Label", &mut problems) },
            pnlController: Layout { id: handles::resolve(ui, root, "pnlController", "Layout", &mut problems) },
            pnlToolbar: Panel { id: handles::resolve(ui, root, "pnlToolbar", "Panel", &mut problems) },
            lblToolbarTitle: Label { id: handles::resolve(ui, root, "lblToolbarTitle", "Label", &mut problems) },
            lblToolbarRole: Label { id: handles::resolve(ui, root, "lblToolbarRole", "Label", &mut problems) },
            btnSwitchRole: Button { id: handles::resolve(ui, root, "btnSwitchRole", "Button", &mut problems) },
            btnRefresh: Button { id: handles::resolve(ui, root, "btnRefresh", "Button", &mut problems) },
            btnLoopbacks: Button { id: handles::resolve(ui, root, "btnLoopbacks", "Button", &mut problems) },
            btnSync: Button { id: handles::resolve(ui, root, "btnSync", "Button", &mut problems) },
            btnAddPair: Button { id: handles::resolve(ui, root, "btnAddPair", "Button", &mut problems) },
            lblNetwork: Label { id: handles::resolve(ui, root, "lblNetwork", "Label", &mut problems) },
            pnlSide: Panel { id: handles::resolve(ui, root, "pnlSide", "Panel", &mut problems) },
            sbxCable: ScrollBox { id: handles::resolve(ui, root, "sbxCable", "ScrollBox", &mut problems) },
            lblCableHeader: Label { id: handles::resolve(ui, root, "lblCableHeader", "Label", &mut problems) },
            lblCablePath: Label { id: handles::resolve(ui, root, "lblCablePath", "Label", &mut problems) },
            pnlGainCaption: Layout { id: handles::resolve(ui, root, "pnlGainCaption", "Layout", &mut problems) },
            lblGainValue: Label { id: handles::resolve(ui, root, "lblGainValue", "Label", &mut problems) },
            lblGainCaption: Label { id: handles::resolve(ui, root, "lblGainCaption", "Label", &mut problems) },
            tbGain: TrackBar { id: handles::resolve(ui, root, "tbGain", "TrackBar", &mut problems) },
            pnlGainButtons: Layout { id: handles::resolve(ui, root, "pnlGainButtons", "Layout", &mut problems) },
            btnZeroDb: Button { id: handles::resolve(ui, root, "btnZeroDb", "Button", &mut problems) },
            btnMute: Button { id: handles::resolve(ui, root, "btnMute", "Button", &mut problems) },
            divCable: Divider { id: handles::resolve(ui, root, "divCable", "Divider", &mut problems) },
            lblCableState: Label { id: handles::resolve(ui, root, "lblCableState", "Label", &mut problems) },
            lblCableLatency: Label { id: handles::resolve(ui, root, "lblCableLatency", "Label", &mut problems) },
            lblCableBuffer: Label { id: handles::resolve(ui, root, "lblCableBuffer", "Label", &mut problems) },
            lblCableDrift: Label { id: handles::resolve(ui, root, "lblCableDrift", "Label", &mut problems) },
            btnRemoveCable: Button { id: handles::resolve(ui, root, "btnRemoveCable", "Button", &mut problems) },
            lblCableHint: Label { id: handles::resolve(ui, root, "lblCableHint", "Label", &mut problems) },
            sbxDevice: ScrollBox { id: handles::resolve(ui, root, "sbxDevice", "ScrollBox", &mut problems) },
            lblDeviceHeader: Label { id: handles::resolve(ui, root, "lblDeviceHeader", "Label", &mut problems) },
            lblDevName: Label { id: handles::resolve(ui, root, "lblDevName", "Label", &mut problems) },
            lblDevMeta: Label { id: handles::resolve(ui, root, "lblDevMeta", "Label", &mut problems) },
            pnlPair: Layout { id: handles::resolve(ui, root, "pnlPair", "Layout", &mut problems) },
            lblPairTitle: Label { id: handles::resolve(ui, root, "lblPairTitle", "Label", &mut problems) },
            edPairName: Edit { id: handles::resolve(ui, root, "edPairName", "Edit", &mut problems) },
            lblPairHint: Label { id: handles::resolve(ui, root, "lblPairHint", "Label", &mut problems) },
            btnRemovePair: Button { id: handles::resolve(ui, root, "btnRemovePair", "Button", &mut problems) },
            pnlMode: Layout { id: handles::resolve(ui, root, "pnlMode", "Layout", &mut problems) },
            lblModeCaption: Label { id: handles::resolve(ui, root, "lblModeCaption", "Label", &mut problems) },
            segMode: SegmentedControl { id: handles::resolve(ui, root, "segMode", "SegmentedControl", &mut problems) },
            lblModeHint: Label { id: handles::resolve(ui, root, "lblModeHint", "Label", &mut problems) },
            pnlPeriod: Layout { id: handles::resolve(ui, root, "pnlPeriod", "Layout", &mut problems) },
            lblPeriodCaption: Label { id: handles::resolve(ui, root, "lblPeriodCaption", "Label", &mut problems) },
            cbPeriod: ComboBox { id: handles::resolve(ui, root, "cbPeriod", "ComboBox", &mut problems) },
            lblPeriodHint: Label { id: handles::resolve(ui, root, "lblPeriodHint", "Label", &mut problems) },
            lblRunning: Label { id: handles::resolve(ui, root, "lblRunning", "Label", &mut problems) },
            lblDelayCaption: Label { id: handles::resolve(ui, root, "lblDelayCaption", "Label", &mut problems) },
            pnlDelay: Layout { id: handles::resolve(ui, root, "pnlDelay", "Layout", &mut problems) },
            nbDelay: NumberBox { id: handles::resolve(ui, root, "nbDelay", "NumberBox", &mut problems) },
            tbDelay: TrackBar { id: handles::resolve(ui, root, "tbDelay", "TrackBar", &mut problems) },
            lblDelayHint: Label { id: handles::resolve(ui, root, "lblDelayHint", "Label", &mut problems) },
            lblDescCaption: Label { id: handles::resolve(ui, root, "lblDescCaption", "Label", &mut problems) },
            mmDescription: Memo { id: handles::resolve(ui, root, "mmDescription", "Memo", &mut problems) },
            lblDevId: Label { id: handles::resolve(ui, root, "lblDevId", "Label", &mut problems) },
            sbxSync: ScrollBox { id: handles::resolve(ui, root, "sbxSync", "ScrollBox", &mut problems) },
            lblSyncHeader: Label { id: handles::resolve(ui, root, "lblSyncHeader", "Label", &mut problems) },
            lblSyncIntro: Label { id: handles::resolve(ui, root, "lblSyncIntro", "Label", &mut problems) },
            lblSyncMicCaption: Label { id: handles::resolve(ui, root, "lblSyncMicCaption", "Label", &mut problems) },
            cbSyncMic: ComboBox { id: handles::resolve(ui, root, "cbSyncMic", "ComboBox", &mut problems) },
            lblSyncOutputsCaption: Label { id: handles::resolve(ui, root, "lblSyncOutputsCaption", "Label", &mut problems) },
            lbSyncOutputs: ListBox { id: handles::resolve(ui, root, "lbSyncOutputs", "ListBox", &mut problems) },
            lblSyncOutputsHint: Label { id: handles::resolve(ui, root, "lblSyncOutputsHint", "Label", &mut problems) },
            pnlSyncButtons: Layout { id: handles::resolve(ui, root, "pnlSyncButtons", "Layout", &mut problems) },
            btnSyncStart: Button { id: handles::resolve(ui, root, "btnSyncStart", "Button", &mut problems) },
            btnSyncStop: Button { id: handles::resolve(ui, root, "btnSyncStop", "Button", &mut problems) },
            pbSync: ProgressBar { id: handles::resolve(ui, root, "pbSync", "ProgressBar", &mut problems) },
            lblSyncStatus: Label { id: handles::resolve(ui, root, "lblSyncStatus", "Label", &mut problems) },
            lvSyncResults: ListView { id: handles::resolve(ui, root, "lvSyncResults", "ListView", &mut problems) },
            pnlSyncApply: Layout { id: handles::resolve(ui, root, "pnlSyncApply", "Layout", &mut problems) },
            btnSyncApply: Button { id: handles::resolve(ui, root, "btnSyncApply", "Button", &mut problems) },
            btnSyncClose: Button { id: handles::resolve(ui, root, "btnSyncClose", "Button", &mut problems) },
            ngRoutes: NodeGraph { id: handles::resolve(ui, root, "ngRoutes", "NodeGraph", &mut problems) },
            pnlParticipant: Layout { id: handles::resolve(ui, root, "pnlParticipant", "Layout", &mut problems) },
            pnlPartHeader: Layout { id: handles::resolve(ui, root, "pnlPartHeader", "Layout", &mut problems) },
            lblPartTitle: Label { id: handles::resolve(ui, root, "lblPartTitle", "Label", &mut problems) },
            btnPartSwitchRole: Button { id: handles::resolve(ui, root, "btnPartSwitchRole", "Button", &mut problems) },
            lblPartStatus: Label { id: handles::resolve(ui, root, "lblPartStatus", "Label", &mut problems) },
            lblAddressCaption: Label { id: handles::resolve(ui, root, "lblAddressCaption", "Label", &mut problems) },
            pnlAddress: Layout { id: handles::resolve(ui, root, "pnlAddress", "Layout", &mut problems) },
            btnAuto: Button { id: handles::resolve(ui, root, "btnAuto", "Button", &mut problems) },
            btnConnect: Button { id: handles::resolve(ui, root, "btnConnect", "Button", &mut problems) },
            edAddress: Edit { id: handles::resolve(ui, root, "edAddress", "Edit", &mut problems) },
            lblAddressHint: Label { id: handles::resolve(ui, root, "lblAddressHint", "Label", &mut problems) },
            lblNetError: Label { id: handles::resolve(ui, root, "lblNetError", "Label", &mut problems) },
            lblPartNote: Label { id: handles::resolve(ui, root, "lblPartNote", "Label", &mut problems) },
            lstDevices: VirtualList { id: handles::resolve(ui, root, "lstDevices", "VirtualList", &mut problems) },
            pnlSectionRow: Layout { id: handles::resolve(ui, root, "pnlSectionRow", "Layout", &mut problems) },
            icnSection: Icon { id: handles::resolve(ui, root, "icnSection", "Icon", &mut problems) },
            lblSection: Label { id: handles::resolve(ui, root, "lblSection", "Label", &mut problems) },
            pnlDeviceRow: Layout { id: handles::resolve(ui, root, "pnlDeviceRow", "Layout", &mut problems) },
            lblDeviceName: Label { id: handles::resolve(ui, root, "lblDeviceName", "Label", &mut problems) },
            lblDeviceDefault: Label { id: handles::resolve(ui, root, "lblDeviceDefault", "Label", &mut problems) },
            lmDevice: LevelMeter { id: handles::resolve(ui, root, "lmDevice", "LevelMeter", &mut problems) },
            sbMessage: Snackbar { id: handles::resolve(ui, root, "sbMessage", "Snackbar", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmMain não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmMainComponents {
            form: instance.form,
            trayMain: instance.trayMain,
            pmTray: instance.pmTray,
            miOpen: instance.miOpen,
            miQuit: instance.miQuit,
            dlgSwitchRole: instance.dlgSwitchRole,
            dlgNewPair: instance.dlgNewPair,
            dlgRemovePair: instance.dlgRemovePair,
            pnlFirewall: instance.pnlFirewall,
            icnFirewall: instance.icnFirewall,
            btnFirewallCheck: instance.btnFirewallCheck,
            btnFirewallAllow: instance.btnFirewallAllow,
            lblFirewall: instance.lblFirewall,
            pnlRoles: instance.pnlRoles,
            pnlRolesBox: instance.pnlRolesBox,
            lblRolesTitle: instance.lblRolesTitle,
            lblRolesSubtitle: instance.lblRolesSubtitle,
            pnlRoleCards: instance.pnlRoleCards,
            cardController: instance.cardController,
            icnController: instance.icnController,
            lblControllerTitle: instance.lblControllerTitle,
            lblControllerText: instance.lblControllerText,
            lblControllerBusy: instance.lblControllerBusy,
            cardParticipant: instance.cardParticipant,
            icnParticipant: instance.icnParticipant,
            lblParticipantTitle: instance.lblParticipantTitle,
            lblParticipantText: instance.lblParticipantText,
            lblParticipantNote: instance.lblParticipantNote,
            lblRolesError: instance.lblRolesError,
            pnlController: instance.pnlController,
            pnlToolbar: instance.pnlToolbar,
            lblToolbarTitle: instance.lblToolbarTitle,
            lblToolbarRole: instance.lblToolbarRole,
            btnSwitchRole: instance.btnSwitchRole,
            btnRefresh: instance.btnRefresh,
            btnLoopbacks: instance.btnLoopbacks,
            btnSync: instance.btnSync,
            btnAddPair: instance.btnAddPair,
            lblNetwork: instance.lblNetwork,
            pnlSide: instance.pnlSide,
            sbxCable: instance.sbxCable,
            lblCableHeader: instance.lblCableHeader,
            lblCablePath: instance.lblCablePath,
            pnlGainCaption: instance.pnlGainCaption,
            lblGainValue: instance.lblGainValue,
            lblGainCaption: instance.lblGainCaption,
            tbGain: instance.tbGain,
            pnlGainButtons: instance.pnlGainButtons,
            btnZeroDb: instance.btnZeroDb,
            btnMute: instance.btnMute,
            divCable: instance.divCable,
            lblCableState: instance.lblCableState,
            lblCableLatency: instance.lblCableLatency,
            lblCableBuffer: instance.lblCableBuffer,
            lblCableDrift: instance.lblCableDrift,
            btnRemoveCable: instance.btnRemoveCable,
            lblCableHint: instance.lblCableHint,
            sbxDevice: instance.sbxDevice,
            lblDeviceHeader: instance.lblDeviceHeader,
            lblDevName: instance.lblDevName,
            lblDevMeta: instance.lblDevMeta,
            pnlPair: instance.pnlPair,
            lblPairTitle: instance.lblPairTitle,
            edPairName: instance.edPairName,
            lblPairHint: instance.lblPairHint,
            btnRemovePair: instance.btnRemovePair,
            pnlMode: instance.pnlMode,
            lblModeCaption: instance.lblModeCaption,
            segMode: instance.segMode,
            lblModeHint: instance.lblModeHint,
            pnlPeriod: instance.pnlPeriod,
            lblPeriodCaption: instance.lblPeriodCaption,
            cbPeriod: instance.cbPeriod,
            lblPeriodHint: instance.lblPeriodHint,
            lblRunning: instance.lblRunning,
            lblDelayCaption: instance.lblDelayCaption,
            pnlDelay: instance.pnlDelay,
            nbDelay: instance.nbDelay,
            tbDelay: instance.tbDelay,
            lblDelayHint: instance.lblDelayHint,
            lblDescCaption: instance.lblDescCaption,
            mmDescription: instance.mmDescription,
            lblDevId: instance.lblDevId,
            sbxSync: instance.sbxSync,
            lblSyncHeader: instance.lblSyncHeader,
            lblSyncIntro: instance.lblSyncIntro,
            lblSyncMicCaption: instance.lblSyncMicCaption,
            cbSyncMic: instance.cbSyncMic,
            lblSyncOutputsCaption: instance.lblSyncOutputsCaption,
            lbSyncOutputs: instance.lbSyncOutputs,
            lblSyncOutputsHint: instance.lblSyncOutputsHint,
            pnlSyncButtons: instance.pnlSyncButtons,
            btnSyncStart: instance.btnSyncStart,
            btnSyncStop: instance.btnSyncStop,
            pbSync: instance.pbSync,
            lblSyncStatus: instance.lblSyncStatus,
            lvSyncResults: instance.lvSyncResults,
            pnlSyncApply: instance.pnlSyncApply,
            btnSyncApply: instance.btnSyncApply,
            btnSyncClose: instance.btnSyncClose,
            ngRoutes: instance.ngRoutes,
            pnlParticipant: instance.pnlParticipant,
            pnlPartHeader: instance.pnlPartHeader,
            lblPartTitle: instance.lblPartTitle,
            btnPartSwitchRole: instance.btnPartSwitchRole,
            lblPartStatus: instance.lblPartStatus,
            lblAddressCaption: instance.lblAddressCaption,
            pnlAddress: instance.pnlAddress,
            btnAuto: instance.btnAuto,
            btnConnect: instance.btnConnect,
            edAddress: instance.edAddress,
            lblAddressHint: instance.lblAddressHint,
            lblNetError: instance.lblNetError,
            lblPartNote: instance.lblPartNote,
            lstDevices: instance.lstDevices,
            pnlSectionRow: instance.pnlSectionRow,
            icnSection: instance.icnSection,
            lblSection: instance.lblSection,
            pnlDeviceRow: instance.pnlDeviceRow,
            lblDeviceName: instance.lblDeviceName,
            lblDeviceDefault: instance.lblDeviceDefault,
            lmDevice: instance.lmDevice,
            sbMessage: instance.sbMessage,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmMain aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmMain chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmMainComponents> {
        ui.form_components(ui.find_path("frmMain")?)
    }

    /// Cria o frmMain (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmMain")
    }

    /// Cria mais um frmMain dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmMain`, `frmMain2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmMainComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmMain")?;
        let name = ui.free_name_in(parent, "frmMain");
        if let Err(e) = ui.set_name(root, &name).and_then(|_| ui.set_parent(root, Some(parent))) {
            ui.free(root);
            return Err(e);
        }
        // Como o componente Frame: sem `fill` próprio, transparente (G05).
        if matches!(ui.get_prop(root, "fill"), Ok(aylis::prelude::PropValue::Null)) {
            let _ = ui.set_prop(root, "fill", aylis::prelude::Color::TRANSPARENT);
        }
        ui.form_components(root).ok_or(aylis::prelude::Error::InvalidId)
    }

    /// Os componentes de uma instância do frmMain (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmMainComponents> {
        ui.form_components(root)
    }

    /// O frmMain aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmMain, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmMain> {
        ui.form_instance(ui.find_path("frmMain")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmMain> {
        let form = ui.find_path("frmMain")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnFirewallCheck" => Some(self.btnFirewallCheck),
            "btnFirewallAllow" => Some(self.btnFirewallAllow),
            "btnSwitchRole" => Some(self.btnSwitchRole),
            "btnRefresh" => Some(self.btnRefresh),
            "btnLoopbacks" => Some(self.btnLoopbacks),
            "btnSync" => Some(self.btnSync),
            "btnAddPair" => Some(self.btnAddPair),
            "btnZeroDb" => Some(self.btnZeroDb),
            "btnMute" => Some(self.btnMute),
            "btnRemoveCable" => Some(self.btnRemoveCable),
            "btnRemovePair" => Some(self.btnRemovePair),
            "btnSyncStart" => Some(self.btnSyncStart),
            "btnSyncStop" => Some(self.btnSyncStop),
            "btnSyncApply" => Some(self.btnSyncApply),
            "btnSyncClose" => Some(self.btnSyncClose),
            "btnPartSwitchRole" => Some(self.btnPartSwitchRole),
            "btnAuto" => Some(self.btnAuto),
            "btnConnect" => Some(self.btnConnect),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Card deste form com o nome (`None` se não há um Card com ele).
    pub fn find_card(&self, name: &str) -> Option<Card> {
        match name {
            "cardController" => Some(self.cardController),
            "cardParticipant" => Some(self.cardParticipant),
            _ => None,
        }
    }

    /// O Card que disparou o evento (`None` se o `sender` não é um Card deste form).
    pub fn sender_as_card(&self, ui: &Ui, sender: ComponentId) -> Option<Card> {
        self.find_card(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbPeriod" => Some(self.cbPeriod),
            "cbSyncMic" => Some(self.cbSyncMic),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O Divider deste form com o nome (`None` se não há um Divider com ele).
    pub fn find_divider(&self, name: &str) -> Option<Divider> {
        match name {
            "divCable" => Some(self.divCable),
            _ => None,
        }
    }

    /// O Divider que disparou o evento (`None` se o `sender` não é um Divider deste form).
    pub fn sender_as_divider(&self, ui: &Ui, sender: ComponentId) -> Option<Divider> {
        self.find_divider(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edPairName" => Some(self.edPairName),
            "edAddress" => Some(self.edAddress),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icnFirewall" => Some(self.icnFirewall),
            "icnController" => Some(self.icnController),
            "icnParticipant" => Some(self.icnParticipant),
            "icnSection" => Some(self.icnSection),
            _ => None,
        }
    }

    /// O Icon que disparou o evento (`None` se o `sender` não é um Icon deste form).
    pub fn sender_as_icon(&self, ui: &Ui, sender: ComponentId) -> Option<Icon> {
        self.find_icon(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblFirewall" => Some(self.lblFirewall),
            "lblRolesTitle" => Some(self.lblRolesTitle),
            "lblRolesSubtitle" => Some(self.lblRolesSubtitle),
            "lblControllerTitle" => Some(self.lblControllerTitle),
            "lblControllerText" => Some(self.lblControllerText),
            "lblControllerBusy" => Some(self.lblControllerBusy),
            "lblParticipantTitle" => Some(self.lblParticipantTitle),
            "lblParticipantText" => Some(self.lblParticipantText),
            "lblParticipantNote" => Some(self.lblParticipantNote),
            "lblRolesError" => Some(self.lblRolesError),
            "lblToolbarTitle" => Some(self.lblToolbarTitle),
            "lblToolbarRole" => Some(self.lblToolbarRole),
            "lblNetwork" => Some(self.lblNetwork),
            "lblCableHeader" => Some(self.lblCableHeader),
            "lblCablePath" => Some(self.lblCablePath),
            "lblGainValue" => Some(self.lblGainValue),
            "lblGainCaption" => Some(self.lblGainCaption),
            "lblCableState" => Some(self.lblCableState),
            "lblCableLatency" => Some(self.lblCableLatency),
            "lblCableBuffer" => Some(self.lblCableBuffer),
            "lblCableDrift" => Some(self.lblCableDrift),
            "lblCableHint" => Some(self.lblCableHint),
            "lblDeviceHeader" => Some(self.lblDeviceHeader),
            "lblDevName" => Some(self.lblDevName),
            "lblDevMeta" => Some(self.lblDevMeta),
            "lblPairTitle" => Some(self.lblPairTitle),
            "lblPairHint" => Some(self.lblPairHint),
            "lblModeCaption" => Some(self.lblModeCaption),
            "lblModeHint" => Some(self.lblModeHint),
            "lblPeriodCaption" => Some(self.lblPeriodCaption),
            "lblPeriodHint" => Some(self.lblPeriodHint),
            "lblRunning" => Some(self.lblRunning),
            "lblDelayCaption" => Some(self.lblDelayCaption),
            "lblDelayHint" => Some(self.lblDelayHint),
            "lblDescCaption" => Some(self.lblDescCaption),
            "lblDevId" => Some(self.lblDevId),
            "lblSyncHeader" => Some(self.lblSyncHeader),
            "lblSyncIntro" => Some(self.lblSyncIntro),
            "lblSyncMicCaption" => Some(self.lblSyncMicCaption),
            "lblSyncOutputsCaption" => Some(self.lblSyncOutputsCaption),
            "lblSyncOutputsHint" => Some(self.lblSyncOutputsHint),
            "lblSyncStatus" => Some(self.lblSyncStatus),
            "lblPartTitle" => Some(self.lblPartTitle),
            "lblPartStatus" => Some(self.lblPartStatus),
            "lblAddressCaption" => Some(self.lblAddressCaption),
            "lblAddressHint" => Some(self.lblAddressHint),
            "lblNetError" => Some(self.lblNetError),
            "lblPartNote" => Some(self.lblPartNote),
            "lblSection" => Some(self.lblSection),
            "lblDeviceName" => Some(self.lblDeviceName),
            "lblDeviceDefault" => Some(self.lblDeviceDefault),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Layout deste form com o nome (`None` se não há um Layout com ele).
    pub fn find_layout(&self, name: &str) -> Option<Layout> {
        match name {
            "pnlRoles" => Some(self.pnlRoles),
            "pnlRolesBox" => Some(self.pnlRolesBox),
            "pnlRoleCards" => Some(self.pnlRoleCards),
            "pnlController" => Some(self.pnlController),
            "pnlGainCaption" => Some(self.pnlGainCaption),
            "pnlGainButtons" => Some(self.pnlGainButtons),
            "pnlPair" => Some(self.pnlPair),
            "pnlMode" => Some(self.pnlMode),
            "pnlPeriod" => Some(self.pnlPeriod),
            "pnlDelay" => Some(self.pnlDelay),
            "pnlSyncButtons" => Some(self.pnlSyncButtons),
            "pnlSyncApply" => Some(self.pnlSyncApply),
            "pnlParticipant" => Some(self.pnlParticipant),
            "pnlPartHeader" => Some(self.pnlPartHeader),
            "pnlAddress" => Some(self.pnlAddress),
            "pnlSectionRow" => Some(self.pnlSectionRow),
            "pnlDeviceRow" => Some(self.pnlDeviceRow),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O LevelMeter deste form com o nome (`None` se não há um LevelMeter com ele).
    pub fn find_level_meter(&self, name: &str) -> Option<LevelMeter> {
        match name {
            "lmDevice" => Some(self.lmDevice),
            _ => None,
        }
    }

    /// O LevelMeter que disparou o evento (`None` se o `sender` não é um LevelMeter deste form).
    pub fn sender_as_level_meter(&self, ui: &Ui, sender: ComponentId) -> Option<LevelMeter> {
        self.find_level_meter(ui.name(sender)?)
    }

    /// O ListBox deste form com o nome (`None` se não há um ListBox com ele).
    pub fn find_list_box(&self, name: &str) -> Option<ListBox> {
        match name {
            "lbSyncOutputs" => Some(self.lbSyncOutputs),
            _ => None,
        }
    }

    /// O ListBox que disparou o evento (`None` se o `sender` não é um ListBox deste form).
    pub fn sender_as_list_box(&self, ui: &Ui, sender: ComponentId) -> Option<ListBox> {
        self.find_list_box(ui.name(sender)?)
    }

    /// O ListView deste form com o nome (`None` se não há um ListView com ele).
    pub fn find_list_view(&self, name: &str) -> Option<ListView> {
        match name {
            "lvSyncResults" => Some(self.lvSyncResults),
            _ => None,
        }
    }

    /// O ListView que disparou o evento (`None` se o `sender` não é um ListView deste form).
    pub fn sender_as_list_view(&self, ui: &Ui, sender: ComponentId) -> Option<ListView> {
        self.find_list_view(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "mmDescription" => Some(self.mmDescription),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O MenuItem deste form com o nome (`None` se não há um MenuItem com ele).
    pub fn find_menu_item(&self, name: &str) -> Option<MenuItem> {
        match name {
            "miOpen" => Some(self.miOpen),
            "miQuit" => Some(self.miQuit),
            _ => None,
        }
    }

    /// O MenuItem que disparou o evento (`None` se o `sender` não é um MenuItem deste form).
    pub fn sender_as_menu_item(&self, ui: &Ui, sender: ComponentId) -> Option<MenuItem> {
        self.find_menu_item(ui.name(sender)?)
    }

    /// O MessageDialog deste form com o nome (`None` se não há um MessageDialog com ele).
    pub fn find_message_dialog(&self, name: &str) -> Option<MessageDialog> {
        match name {
            "dlgSwitchRole" => Some(self.dlgSwitchRole),
            "dlgNewPair" => Some(self.dlgNewPair),
            "dlgRemovePair" => Some(self.dlgRemovePair),
            _ => None,
        }
    }

    /// O MessageDialog que disparou o evento (`None` se o `sender` não é um MessageDialog deste form).
    pub fn sender_as_message_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<MessageDialog> {
        self.find_message_dialog(ui.name(sender)?)
    }

    /// O NodeGraph deste form com o nome (`None` se não há um NodeGraph com ele).
    pub fn find_node_graph(&self, name: &str) -> Option<NodeGraph> {
        match name {
            "ngRoutes" => Some(self.ngRoutes),
            _ => None,
        }
    }

    /// O NodeGraph que disparou o evento (`None` se o `sender` não é um NodeGraph deste form).
    pub fn sender_as_node_graph(&self, ui: &Ui, sender: ComponentId) -> Option<NodeGraph> {
        self.find_node_graph(ui.name(sender)?)
    }

    /// O NumberBox deste form com o nome (`None` se não há um NumberBox com ele).
    pub fn find_number_box(&self, name: &str) -> Option<NumberBox> {
        match name {
            "nbDelay" => Some(self.nbDelay),
            _ => None,
        }
    }

    /// O NumberBox que disparou o evento (`None` se o `sender` não é um NumberBox deste form).
    pub fn sender_as_number_box(&self, ui: &Ui, sender: ComponentId) -> Option<NumberBox> {
        self.find_number_box(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlFirewall" => Some(self.pnlFirewall),
            "pnlToolbar" => Some(self.pnlToolbar),
            "pnlSide" => Some(self.pnlSide),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O PopupMenu deste form com o nome (`None` se não há um PopupMenu com ele).
    pub fn find_popup_menu(&self, name: &str) -> Option<PopupMenu> {
        match name {
            "pmTray" => Some(self.pmTray),
            _ => None,
        }
    }

    /// O PopupMenu que disparou o evento (`None` se o `sender` não é um PopupMenu deste form).
    pub fn sender_as_popup_menu(&self, ui: &Ui, sender: ComponentId) -> Option<PopupMenu> {
        self.find_popup_menu(ui.name(sender)?)
    }

    /// O ProgressBar deste form com o nome (`None` se não há um ProgressBar com ele).
    pub fn find_progress_bar(&self, name: &str) -> Option<ProgressBar> {
        match name {
            "pbSync" => Some(self.pbSync),
            _ => None,
        }
    }

    /// O ProgressBar que disparou o evento (`None` se o `sender` não é um ProgressBar deste form).
    pub fn sender_as_progress_bar(&self, ui: &Ui, sender: ComponentId) -> Option<ProgressBar> {
        self.find_progress_bar(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "sbxCable" => Some(self.sbxCable),
            "sbxDevice" => Some(self.sbxDevice),
            "sbxSync" => Some(self.sbxSync),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O SegmentedControl deste form com o nome (`None` se não há um SegmentedControl com ele).
    pub fn find_segmented_control(&self, name: &str) -> Option<SegmentedControl> {
        match name {
            "segMode" => Some(self.segMode),
            _ => None,
        }
    }

    /// O SegmentedControl que disparou o evento (`None` se o `sender` não é um SegmentedControl deste form).
    pub fn sender_as_segmented_control(&self, ui: &Ui, sender: ComponentId) -> Option<SegmentedControl> {
        self.find_segmented_control(ui.name(sender)?)
    }

    /// O Snackbar deste form com o nome (`None` se não há um Snackbar com ele).
    pub fn find_snackbar(&self, name: &str) -> Option<Snackbar> {
        match name {
            "sbMessage" => Some(self.sbMessage),
            _ => None,
        }
    }

    /// O Snackbar que disparou o evento (`None` se o `sender` não é um Snackbar deste form).
    pub fn sender_as_snackbar(&self, ui: &Ui, sender: ComponentId) -> Option<Snackbar> {
        self.find_snackbar(ui.name(sender)?)
    }

    /// O TrackBar deste form com o nome (`None` se não há um TrackBar com ele).
    pub fn find_track_bar(&self, name: &str) -> Option<TrackBar> {
        match name {
            "tbGain" => Some(self.tbGain),
            "tbDelay" => Some(self.tbDelay),
            _ => None,
        }
    }

    /// O TrackBar que disparou o evento (`None` se o `sender` não é um TrackBar deste form).
    pub fn sender_as_track_bar(&self, ui: &Ui, sender: ComponentId) -> Option<TrackBar> {
        self.find_track_bar(ui.name(sender)?)
    }

    /// O TrayIcon deste form com o nome (`None` se não há um TrayIcon com ele).
    pub fn find_tray_icon(&self, name: &str) -> Option<TrayIcon> {
        match name {
            "trayMain" => Some(self.trayMain),
            _ => None,
        }
    }

    /// O TrayIcon que disparou o evento (`None` se o `sender` não é um TrayIcon deste form).
    pub fn sender_as_tray_icon(&self, ui: &Ui, sender: ComponentId) -> Option<TrayIcon> {
        self.find_tray_icon(ui.name(sender)?)
    }

    /// O VirtualList deste form com o nome (`None` se não há um VirtualList com ele).
    pub fn find_virtual_list(&self, name: &str) -> Option<VirtualList> {
        match name {
            "lstDevices" => Some(self.lstDevices),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }
}
