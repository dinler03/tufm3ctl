// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dinler03

//! Graphical interface for tufm3ctl.

mod mouse;
mod theme;
mod views;

use eframe::egui::{self, RichText};
use theme::*;
use tufm3ctl::config::{self, Config};
use tufm3ctl::device::Mouse;
use tufm3ctl::proto::*;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("tufm3ctl-gui")
            .with_inner_size([960.0, 640.0])
            .with_min_inner_size([800.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "TUF M3 Gen II",
        options,
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Lighting,
    Buttons,
    Performance,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    En,
    Tr,
}

impl Lang {
    fn from_env() -> Self {
        let var = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|v| std::env::var(v).ok().filter(|s| !s.is_empty()));
        if var.is_some_and(|v| v.starts_with("tr")) {
            Self::Tr
        } else {
            Self::En
        }
    }

    fn pick<'a>(self, en: &'a str, tr: &'a str) -> &'a str {
        match self {
            Self::En => en,
            Self::Tr => tr,
        }
    }
}

/// State as last read from the mouse, plus the user's pending edits.
struct Loaded {
    info: ProfileInfo,
    device: Config,
    edit: Config,
}

struct App {
    lang: Lang,
    tab: Tab,
    /// Index into `BUTTONS` of the button being edited.
    selected: usize,
    save: bool,
    loaded: Option<Loaded>,
    /// Outcome of the last operation: (is_error, text).
    status: Option<(bool, String)>,
}

fn load() -> Result<Loaded, Box<dyn std::error::Error>> {
    let (info, device) = config::read(&mut Mouse::open()?)?;
    Ok(Loaded {
        info,
        edit: device.clone(),
        device,
    })
}

impl App {
    fn new() -> Self {
        let mut app = Self {
            lang: Lang::from_env(),
            tab: Tab::Lighting,
            selected: 3,
            save: true,
            loaded: None,
            status: None,
        };
        app.reload();
        app
    }

    fn reload(&mut self) {
        match load() {
            Ok(l) => {
                self.loaded = Some(l);
                self.status = None;
            }
            Err(e) => {
                self.loaded = None;
                self.status = Some((true, e.to_string()));
            }
        }
    }

    // The device is reopened for every operation, so replugging the mouse just works.
    fn apply(&mut self) {
        let Some(l) = &self.loaded else { return };
        let result = Mouse::open()
            .map_err(Into::into)
            .and_then(|mut m| config::apply(&mut m, &l.device, &l.edit, self.save));
        // Read back, so the window shows what the mouse really holds.
        self.reload();
        match result {
            Ok(()) => {
                let text = self.lang.pick("Applied.", "Uygulandı.");
                self.status.get_or_insert((false, text.to_string()));
            }
            Err(e) => self.status = Some((true, e.to_string())),
        }
    }

    fn switch_profile(&mut self, index: u8) {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            Mouse::open()?.xfer(&req_set_profile(index)?)?;
            Ok(())
        })();
        self.reload();
        if let Err(e) = result {
            self.status = Some((true, e.to_string()));
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let mut switch_to = None;
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(RichText::new("TUF Gaming M3 Gen II").size(20.0));
                let (color, text) = if self.loaded.is_some() {
                    (OK, lang.pick("Connected", "Bağlı"))
                } else {
                    (DANGER, lang.pick("Not connected", "Bağlı değil"))
                };
                ui.label(RichText::new(text).size(13.0).color(color));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for (value, text) in [(Lang::En, "EN"), (Lang::Tr, "TR")] {
                    if chip(ui, self.lang == value, text, egui::vec2(40.0, 32.0)).clicked() {
                        self.lang = value;
                    }
                }
                let Some(l) = &self.loaded else { return };
                ui.add_space(24.0);
                let clean = l.edit == l.device;
                ui.add_enabled_ui(clean, |ui| {
                    // Laid out right to left, so add the last profile first.
                    for i in (0..NUM_PROFILES).rev() {
                        let chosen = l.info.profile == i;
                        if chip(ui, chosen, &(i + 1).to_string(), egui::vec2(36.0, 32.0)).clicked()
                            && !chosen
                        {
                            switch_to = Some(i);
                        }
                    }
                })
                .response
                .on_disabled_hover_text(lang.pick(
                    "Apply or revert your changes to switch profiles.",
                    "Profil değiştirmek için önce değişiklikleri uygulayın veya geri alın.",
                ));
                ui.label(muted(lang.pick("Profile", "Profil")));
            });
        });
        if let Some(i) = switch_to {
            self.switch_profile(i);
        }
    }

    fn footer(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let (mut apply, mut revert, mut reload) = (false, false, false);
        let pending = self
            .loaded
            .as_ref()
            .map(|l| config::changes(&l.device, &l.edit).map(|c| c.len()));
        let dirty = self.loaded.as_ref().is_some_and(|l| l.edit != l.device);
        let valid = !matches!(pending, Some(Err(_)));
        ui.horizontal(|ui| {
            switch(
                ui,
                &mut self.save,
                lang.pick("Keep after unplugging", "Fişten çekince kalsın"),
            );
            ui.label(lang.pick("Keep after unplugging", "Fişten çekince kalsın"))
                .on_hover_text(lang.pick(
                    "Saves the settings in the mouse's own memory.",
                    "Ayarları farenin kendi belleğine kaydeder.",
                ));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                apply = primary(ui, dirty && valid, lang.pick("Apply", "Uygula"))
                    .on_hover_text("Ctrl+S")
                    .clicked();
                revert = ui
                    .add_enabled(
                        dirty,
                        egui::Button::new(lang.pick("Undo changes", "Geri al")),
                    )
                    .clicked();
                reload = ui.button(lang.pick("Read again", "Yeniden oku")).clicked();
                ui.add_space(8.0);
                if !valid {
                    ui.label(
                        RichText::new(lang.pick(
                            "Keep one button as left click",
                            "Bir tuş sol tık olarak kalmalı",
                        ))
                        .color(DANGER),
                    );
                } else if let Some(Ok(n)) = pending
                    && n > 0
                {
                    let text = if lang == Lang::Tr {
                        format!("{n} değişiklik bekliyor")
                    } else {
                        format!("{n} unapplied change{}", if n == 1 { "" } else { "s" })
                    };
                    ui.label(RichText::new(text).color(ACCENT));
                } else if let Some((is_error, text)) = &self.status {
                    ui.label(RichText::new(text).color(if *is_error { DANGER } else { OK }));
                }
            });
        });
        let shortcut = ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S));
        if apply || (shortcut && dirty && valid) {
            self.apply();
        }
        if revert && let Some(l) = &mut self.loaded {
            l.edit = l.device.clone();
        }
        if reload {
            self.reload();
        }
    }

    /// The mouse drawing on the left.
    fn stage(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let Some(l) = &self.loaded else { return };
        let changed = std::array::from_fn(|i| l.edit.buttons[i] != l.device.buttons[i]);
        let names = std::array::from_fn(|i| {
            format!(
                "{}: {}",
                button_label(lang, BUTTONS[i].0),
                binding_label(lang, l.edit.buttons[i])
            )
        });
        let selected = (self.tab == Tab::Buttons).then_some(self.selected);
        let height = ui.available_height() - 48.0;
        let (clicked, hovered) =
            mouse::show(ui, &l.edit.led, selected, changed, names.clone(), height);
        ui.vertical_centered(|ui| match hovered.or(selected) {
            Some(i) => ui.label(&names[i]),
            None => ui.label(muted(lang.pick(
                "Click a button to change it",
                "Değiştirmek için bir tuşa tıklayın",
            ))),
        });
        if mouse::animated(l.edit.led.mode) {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(33));
        }
        if let Some(i) = clicked {
            self.selected = i;
            self.tab = Tab::Buttons;
        }
    }

    fn page(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        if self.loaded.is_none() {
            card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                title(
                    ui,
                    lang.pick("The mouse could not be read", "Fare okunamadı"),
                );
                ui.label(muted(lang.pick(
                    "Plug it in, move it once to wake it, then try again.",
                    "Fareyi takın, uyanması için bir kez oynatın ve tekrar deneyin.",
                )));
                if let Some((_, error)) = &self.status {
                    ui.label(muted(error.clone()));
                }
                if primary(ui, true, lang.pick("Try again", "Tekrar dene")).clicked() {
                    self.reload();
                }
            });
            return;
        }
        ui.horizontal(|ui| {
            for (tab, en, tr) in [
                (Tab::Lighting, "Lighting", "Aydınlatma"),
                (Tab::Buttons, "Buttons", "Tuşlar"),
                (Tab::Performance, "Performance", "Performans"),
            ] {
                if chip(
                    ui,
                    self.tab == tab,
                    lang.pick(en, tr),
                    egui::vec2(120.0, 36.0),
                )
                .clicked()
                {
                    self.tab = tab;
                }
            }
        });
        ui.add_space(4.0);
        let Some(l) = &mut self.loaded else { return };
        egui::ScrollArea::vertical()
            .id_salt(self.tab as u8)
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                match self.tab {
                    Tab::Lighting => views::lighting(ui, lang, &mut l.edit.led),
                    Tab::Buttons => {
                        views::buttons(ui, lang, &mut l.edit, &l.device, &mut self.selected)
                    }
                    Tab::Performance => views::performance(
                        ui,
                        lang,
                        &mut l.edit.settings,
                        &l.device.settings,
                        l.info.dpi_slot,
                    ),
                }
            });
    }
}

fn button_label(lang: Lang, name: &str) -> &str {
    let (en, tr) = match name {
        "left" => ("Left click", "Sol tık"),
        "right" => ("Right click", "Sağ tık"),
        "middle" => ("Middle click", "Orta tık"),
        "back" => ("Back", "Geri"),
        "forward" => ("Forward", "İleri"),
        "dpi" => ("DPI button", "DPI tuşu"),
        "dpi-cycle" => ("Cycle DPI", "DPI değiştir"),
        "dpi-target" => ("DPI target (hold)", "DPI hedefleme (basılı tut)"),
        "wheel-up" => ("Wheel up", "Tekerlek yukarı"),
        "wheel-down" => ("Wheel down", "Tekerlek aşağı"),
        "back-r" => ("Back (right side)", "Geri (sağ yan)"),
        "forward-r" => ("Forward (right side)", "İleri (sağ yan)"),
        other => return other,
    };
    lang.pick(en, tr)
}

/// "a" -> "A", "enter" -> "Enter", "pageup" -> "Page up".
fn key_label(name: &str) -> String {
    match name {
        "pageup" => "Page up".into(),
        "pagedown" => "Page down".into(),
        _ => {
            let mut chars = name.chars();
            chars
                .next()
                .map(|c| c.to_ascii_uppercase())
                .into_iter()
                .chain(chars)
                .collect()
        }
    }
}

fn binding_label(lang: Lang, b: Binding) -> String {
    if b.code == DISABLED.code {
        return lang.pick("Disabled", "Devre dışı").to_string();
    }
    if b.kind == ActionKind::Key {
        let name = key_name(b.code).map_or_else(|| format!("0x{:02x}", b.code), |n| key_label(&n));
        return format!("{} {name}", lang.pick("Key", "Klavye"));
    }
    let text = describe(b);
    button_label(lang, &text).to_string()
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let bar = egui::Frame::new()
            .fill(BG)
            .inner_margin(egui::Margin::symmetric(24, 8));
        egui::Panel::top("header")
            .frame(bar)
            .show(ui, |ui| self.header(ui));
        egui::Panel::bottom("footer")
            .frame(bar)
            .show(ui, |ui| self.footer(ui));
        if self.loaded.is_some() {
            let stage = egui::Frame::new()
                .fill(BG)
                .inner_margin(egui::Margin::same(16));
            egui::Panel::left("stage")
                .frame(stage)
                .resizable(false)
                .exact_size(320.0)
                .show(ui, |ui| self.stage(ui));
        }
        let body = egui::Frame::new().fill(BG).inner_margin(egui::Margin {
            left: 8,
            right: 24,
            top: 8,
            bottom: 4,
        });
        egui::CentralPanel::default()
            .frame(body)
            .show(ui, |ui| self.page(ui));
    }
}
