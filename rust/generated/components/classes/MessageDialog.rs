
/// Um MessageDialog de um form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageDialog {
    pub id: ComponentId,
}

impl Handle for MessageDialog {
    fn id(&self) -> ComponentId {
        self.id
    }
}

/// Quem disparou um handler tipado (`sender: MessageDialog`): só um MessageDialog.
impl aylis::prelude::FromSender for MessageDialog {
    fn from_sender(ui: &Ui, id: ComponentId) -> Option<Self> {
        (ui.class_name(id) == Some("MessageDialog")).then_some(Self { id })
    }
}

impl MessageDialog {
    pub fn title(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "title"))
    }
    pub fn set_title(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "title", Into::<String>::into(value))
    }
    pub fn text(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "text"))
    }
    pub fn set_text(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "text", Into::<String>::into(value))
    }
    pub fn kind(self, ui: &Ui) -> aylis::prelude::DlgKind {
        handles::read_enum::<aylis::prelude::DlgKind>(ui, self.id, "kind")
    }
    pub fn set_kind(self, ui: &mut Ui, value: aylis::prelude::DlgKind) {
        handles::write(ui, self.id, "kind", PropValue::enum_value(value))
    }
    pub fn buttons(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "buttons"))
    }
    pub fn set_buttons(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "buttons", Into::<String>::into(value))
    }
    pub fn icon(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "icon"))
    }
    pub fn set_icon(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "icon", Into::<String>::into(value))
    }
    pub fn icon_color(self, ui: &Ui) -> aylis::prelude::Color {
        handles::read(ui, self.id, "icon_color").and_then(|v| v.to_color().ok()).unwrap_or_default()
    }
    pub fn set_icon_color(self, ui: &mut Ui, value: impl Into<handles::ColorRef>) {
        handles::write(ui, self.id, "icon_color", Into::<handles::ColorRef>::into(value))
    }
    pub fn input(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "input").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_input(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "input", value)
    }
    pub fn value(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "value"))
    }
    pub fn set_value(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "value", Into::<String>::into(value))
    }
    pub fn required(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "required").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_required(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "required", value)
    }
    pub fn captions(self, ui: &Ui) -> Vec<String> {
        handles::read_list(ui, self.id, "captions")
    }
    pub fn set_captions(self, ui: &mut Ui, value: &[impl AsRef<str>]) {
        handles::write(ui, self.id, "captions", handles::list_value(value))
    }
    pub fn show_icon(self, ui: &Ui) -> bool {
        handles::read(ui, self.id, "show_icon").and_then(|v| v.to_bool().ok()).unwrap_or_default()
    }
    pub fn set_show_icon(self, ui: &mut Ui, value: bool) {
        handles::write(ui, self.id, "show_icon", value)
    }
    pub fn on_close(self, ui: &Ui) -> String {
        handles::text(ui, handles::read(ui, self.id, "on_close"))
    }
    pub fn set_on_close(self, ui: &mut Ui, value: impl Into<String>) {
        handles::write(ui, self.id, "on_close", Into::<String>::into(value))
    }
}
