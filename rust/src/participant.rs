//! A tela do participante: o estado da conexão com o controlador, o endereço digitado (quando a
//! busca automática não acha) e a lista dos dispositivos deste computador com o nível de cada
//! um.
//!
//! A lista é um `VirtualList` com dois modelos de linha desenhados no form (`pnlSectionRow` e
//! `pnlDeviceRow`): nenhum componente é criado por dispositivo.

use std::collections::HashMap;

use aylis::controls::VirtualList;
use aylis::prelude::handles::ColorRef;
use aylis::prelude::*;
use audioroute_net::ParticipantStatus;

use crate::backend::{self, Network};
use crate::controller::meter_fraction;
use crate::generated::FrmMain;

/// Uma linha da lista.
#[derive(Clone, Debug)]
pub enum Row {
    /// O título de um grupo ("Entradas", "Saídas") e o ícone dele.
    Section(&'static str, &'static str),
    Device { id: String, name: String, is_default: bool, output: bool },
}

impl FrmMain {
    pub(crate) fn participant_start(&mut self, ui: &mut Ui) {
        self.data.address_loaded = false;
        self.data.levels.clear();
        let rows = self.data.rows.clone();
        VirtualList::set_kind(ui, self.lstDevices.id, move |i| match rows.borrow().get(i) {
            Some(Row::Section(..)) => "pnlSectionRow".to_string(),
            _ => "pnlDeviceRow".to_string(),
        });
        self.render_status(ui, None);
        if let Network::Participant(status) = backend::network() {
            self.render_status(ui, Some(&status));
        }
        self.run(ui, backend::local_devices, |frm, ui, result| match result {
            Ok(devices) => {
                let inputs = devices.iter().filter(|d| d.kind == "input" && !d.loopback);
                let outputs = devices.iter().filter(|d| d.kind == "output");
                let device = |d: &audioroute_control::Device| Row::Device { id: d.id.clone(), name: d.name.clone(), is_default: d.is_default, output: d.kind == "output" };
                let mut rows = vec![Row::Section("Entradas", "mic")];
                rows.extend(inputs.map(device));
                rows.push(Row::Section("Saídas", "volume"));
                rows.extend(outputs.map(device));
                let count = rows.len() as i64;
                *frm.data.rows.borrow_mut() = rows;
                frm.lstDevices.set_item_count(ui, count);
                let _ = frm.lstDevices.refresh(ui);
            }
            Err(e) => frm.lblNetError.set_text(ui, e),
        });
    }

    pub(crate) fn bind_device_row(&mut self, ui: &mut Ui, index: usize) {
        let row = self.data.rows.borrow().get(index).cloned();
        match row {
            Some(Row::Section(title, icon)) => {
                if let Some(r) = self.lstDevices_pnlSectionRow(ui, index) {
                    r.lblSection.set_text(ui, title);
                    r.icnSection.set_icon(ui, icon);
                }
            }
            Some(Row::Device { id, name, is_default, output }) => {
                let Some(r) = self.lstDevices_pnlDeviceRow(ui, index) else { return };
                r.lblDeviceName.set_text(ui, name);
                r.lblDeviceDefault.set_visible(ui, is_default);
                let level = self.data.levels.get(&id).copied().unwrap_or(0.0);
                r.lmDevice.set_value(ui, meter_fraction(level) as f64);
                r.lmDevice.set_dim(ui, false);
                r.lmDevice.set_accent_color(ui, ColorRef::token(if output { "output" } else { "input" }));
            }
            None => {}
        }
    }

    pub(crate) fn participant_levels(&mut self, ui: &mut Ui, levels: HashMap<String, f32>) {
        self.data.levels = levels;
        // Só as linhas à vista são refeitas.
        let _ = self.lstDevices.refresh(ui);
    }

    pub(crate) fn participant_network(&mut self, ui: &mut Ui, net: &Network) {
        if let Network::Participant(status) = net {
            self.render_status(ui, Some(status));
        }
    }

    fn render_status(&mut self, ui: &mut Ui, status: Option<&ParticipantStatus>) {
        // O endereço salvo entra no campo uma vez; depois o campo é do usuário.
        if let Some(s) = status
            && !self.data.address_loaded
        {
            self.data.address_loaded = true;
            self.edAddress.set_text(ui, s.manual.clone().unwrap_or_default());
        }
        let error = status.filter(|s| s.state != "connected").and_then(|s| s.error.clone());
        self.lblNetError.set_text(ui, error.map(|e| format!("Última tentativa: {e}")).unwrap_or_default());
        let (text, color) = match status {
            None => ("Procurando o controlador principal na rede…".to_string(), "text_muted"),
            Some(s) if s.state == "searching" => ("Procurando o controlador principal na rede…".to_string(), "text_muted"),
            Some(s) if s.state == "connecting" => (format!("Conectando a {}…", s.manual.clone().unwrap_or_default()), "text_muted"),
            Some(s) if s.state == "connected" => {
                let using = if s.streams > 0 { format!(" · {} em uso", s.streams) } else { String::new() };
                let controller = s.controller.clone().unwrap_or_default();
                let address = s.address.clone().unwrap_or_default();
                (format!("Conectado a {controller} ({address}){using}"), "success")
            }
            Some(s) => (s.error.clone().unwrap_or_else(|| "erro na rede".into()), "danger"),
        };
        self.lblPartStatus.set_text(ui, text);
        self.lblPartStatus.set_color(ui, ColorRef::token(color));
    }

    /// O endereço do campo (vazio: a busca automática).
    pub(crate) fn set_controller_address(&mut self, ui: &mut Ui) {
        let text = self.edAddress.text(ui).trim().to_string();
        let address = (!text.is_empty()).then_some(text);
        match backend::set_controller_address(address.as_deref()) {
            Ok(status) => self.render_status(ui, Some(&status)),
            Err(e) => self.message(ui, e),
        }
    }
}
