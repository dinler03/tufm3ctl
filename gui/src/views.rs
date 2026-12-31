// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dinler03

//! The three settings pages.

use crate::theme::*;
use crate::{Lang, binding_label, button_label};
use eframe::egui::{self, Color32, RichText, Sense, Stroke, StrokeKind};
use tufm3ctl::config::Config;
use tufm3ctl::proto::*;

const PRESETS: [[u8; 3]; 10] = [
    [255, 0, 0],
    [255, 110, 0],
    [255, 200, 0],
    [120, 255, 0],
    [0, 255, 90],
    [0, 220, 255],
    [0, 80, 255],
    [140, 0, 255],
    [255, 0, 200],
    [255, 255, 255],
];

fn mode_text(lang: Lang, mode: LedMode) -> (&'static str, &'static str) {
    let (en, tr) = match mode {
        LedMode::Static => (("Static", "One steady color"), ("Sabit", "Tek renk yanar")),
        LedMode::Breathing => (
            ("Breathing", "Fades in and out"),
            ("Nefes alma", "Yavaşça yanıp söner"),
        ),
        LedMode::Cycle => (
            ("Color cycle", "Moves through colors"),
            ("Renk döngüsü", "Renkler sırayla geçer"),
        ),
        LedMode::Rainbow => (("Rainbow", "Spectrum wave"), ("Gökkuşağı", "Renk dalgası")),
        LedMode::Reactive => (
            ("Reactive", "Lights on click"),
            ("Tepkili", "Tıklayınca yanar"),
        ),
        LedMode::Custom => (("Custom", "Stored pattern"), ("Özel", "Kayıtlı desen")),
        LedMode::Battery => (("Battery", "Charge indicator"), ("Pil", "Şarj göstergesi")),
    };
    if lang == Lang::Tr { tr } else { en }
}

pub fn lighting(ui: &mut egui::Ui, lang: Lang, led: &mut Led) {
    section(ui, |ui| {
        title(ui, lang.pick("Color", "Renk"));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for preset in PRESETS {
                let [r, g, b] = preset;
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::click());
                let chosen = led.rgb == preset;
                resp.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::RadioButton,
                        true,
                        chosen,
                        format!("#{r:02x}{g:02x}{b:02x}"),
                    )
                });
                let p = ui.painter();
                p.circle_filled(
                    rect.center(),
                    if resp.hovered() { 13.0 } else { 11.0 },
                    Color32::from_rgb(r, g, b),
                );
                if chosen || resp.has_focus() {
                    p.circle_stroke(rect.center(), 15.0, Stroke::new(2.0, TEXT));
                }
                if resp.clicked() {
                    led.rgb = preset;
                }
            }
            ui.add_space(12.0);
            ui.color_edit_button_srgb(&mut led.rgb)
                .on_hover_text(lang.pick("Any other color", "Başka bir renk"));
        });
    });

    section(ui, |ui| {
        title(ui, lang.pick("Effect", "Efekt"));
        let columns = 4;
        let width = (ui.available_width() - 8.0 * (columns - 1) as f32) / columns as f32;
        egui::Grid::new("effects")
            .spacing([8.0, 8.0])
            .min_col_width(width)
            .show(ui, |ui| {
                for (n, mode) in LedMode::ALL.into_iter().enumerate() {
                    let (name, about) = mode_text(lang, mode);
                    if chip(ui, led.mode == mode, name, egui::vec2(width, 36.0))
                        .on_hover_text(about)
                        .clicked()
                    {
                        led.mode = mode;
                    }
                    if n % columns == columns - 1 {
                        ui.end_row();
                    }
                }
            });
        let about = mode_text(lang, led.mode).1;
        if matches!(led.mode, LedMode::Static | LedMode::Breathing) {
            ui.label(muted(about));
        } else {
            ui.label(muted(format!(
                "{about}. {}",
                lang.pick(
                    "Not yet verified on this mouse.",
                    "Bu farede henüz doğrulanmadı."
                )
            )));
        }
    });

    section(ui, |ui| {
        title(ui, lang.pick("Brightness", "Parlaklık"));
        ui.spacing_mut().slider_width = ui.available_width() - 76.0;
        ui.add(egui::Slider::new(&mut led.brightness, 0..=100).suffix(" %"));
    });
}

/// A full-width card.
fn section(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

fn default_binding(i: usize) -> Binding {
    Binding {
        code: BUTTONS[i].1,
        kind: ActionKind::Button,
    }
}

pub fn buttons(
    ui: &mut egui::Ui,
    lang: Lang,
    edit: &mut Config,
    device: &Config,
    selected: &mut usize,
) {
    {
        let width = (ui.available_width() - 24.0) / 4.0;
        egui::Grid::new("list")
            .spacing([8.0, 8.0])
            .min_col_width(width)
            .show(ui, |ui| {
                for (i, (name, _)) in BUTTONS.iter().enumerate() {
                    let chosen = *selected == i;
                    let (rect, r) = ui.allocate_exact_size(egui::vec2(width, 46.0), Sense::click());
                    let physical = button_label(lang, name);
                    let action = binding_label(lang, edit.buttons[i]);
                    r.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::Role::RadioButton,
                            true,
                            chosen,
                            format!("{physical}: {action}"),
                        )
                    });
                    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                    p.rect_filled(rect, 8.0, if r.hovered() { HOVER } else { RAISED });
                    if chosen {
                        p.rect_stroke(rect, 8.0, Stroke::new(2.0, ACCENT), StrokeKind::Inside);
                    } else if r.has_focus() {
                        p.rect_stroke(rect, 8.0, Stroke::new(1.5, TEXT), StrokeKind::Inside);
                    }
                    let at = rect.left_top() + egui::vec2(10.0, 5.0);
                    p.text(
                        at,
                        egui::Align2::LEFT_TOP,
                        physical,
                        egui::FontId::proportional(12.0),
                        MUTED,
                    );
                    p.text(
                        at + egui::vec2(0.0, 18.0),
                        egui::Align2::LEFT_TOP,
                        &action,
                        egui::FontId::proportional(14.0),
                        TEXT,
                    );
                    if edit.buttons[i] != device.buttons[i] {
                        p.circle_filled(rect.right_top() + egui::vec2(-10.0, 10.0), 4.0, ACCENT);
                    }
                    if r.clicked() {
                        *selected = i;
                    }
                    if i % 4 == 3 {
                        ui.end_row();
                    }
                }
            });
    }

    let i = *selected;
    let name = button_label(lang, BUTTONS[i].0);
    card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut reset_all = false;
        let current = &mut edit.buttons[i];
        title(
            ui,
            &format!("{name}: {}", lang.pick("mouse action", "fare işlevi")),
        );
        ui.horizontal_wrapped(|ui| {
            let actions = BUTTON_TARGETS
                .iter()
                .map(|(_, code)| Binding {
                    code: *code,
                    kind: ActionKind::Button,
                })
                .chain([DISABLED]);
            for b in actions {
                if chip(
                    ui,
                    *current == b,
                    &binding_label(lang, b),
                    egui::vec2(0.0, 32.0),
                )
                .clicked()
                {
                    *current = b;
                }
            }
        });
        title(ui, lang.pick("Or a keyboard key", "Veya klavye tuşu"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            ui.spacing_mut().button_padding = egui::vec2(6.0, 4.0);
            for code in 0..=u8::MAX {
                let Some(key) = key_name(code) else { continue };
                let b = Binding {
                    code,
                    kind: ActionKind::Key,
                };
                if chip(
                    ui,
                    *current == b,
                    &crate::key_label(&key),
                    egui::vec2(34.0, 30.0),
                )
                .clicked()
                {
                    *current = b;
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    *current != default_binding(i),
                    egui::Button::new(lang.pick("Reset this button", "Bu tuşu sıfırla")),
                )
                .clicked()
            {
                *current = default_binding(i);
            }
            reset_all = ui
                .button(lang.pick("Reset all buttons", "Tüm tuşları sıfırla"))
                .clicked();
        });
        if reset_all {
            edit.buttons = std::array::from_fn(default_binding);
        }
    });
}

pub fn performance(
    ui: &mut egui::Ui,
    lang: Lang,
    s: &mut Settings,
    device: &Settings,
    active: Option<u8>,
) {
    section(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        title(ui, lang.pick("Pointer speed (DPI)", "İmleç hızı (DPI)"));
        for (i, dpi) in s.dpi.iter_mut().enumerate() {
            let in_use = active == Some(i as u8);
            ui.horizontal(|ui| {
                let color = if in_use { ACCENT } else { MUTED };
                ui.add_sized(
                    [92.0, 32.0],
                    egui::Label::new(
                        RichText::new(format!("{} {}", lang.pick("Level", "Kademe"), i + 1))
                            .color(color),
                    ),
                )
                .on_hover_text(if in_use {
                    lang.pick("In use now", "Şu an kullanımda")
                } else {
                    ""
                });
                let step = |ui: &mut egui::Ui, text: &str| {
                    ui.add(egui::Button::new(text).min_size(egui::vec2(32.0, 32.0)))
                        .clicked()
                };
                if step(ui, "-") {
                    *dpi = dpi.saturating_sub(DPI_STEP).max(DPI_MIN);
                }
                ui.visuals_mut().widgets.inactive.bg_fill = HOVER;
                ui.spacing_mut().slider_width = (ui.available_width() - 120.0).max(80.0);
                ui.add(
                    egui::Slider::new(dpi, DPI_MIN..=DPI_MAX)
                        .step_by(DPI_STEP as f64)
                        .show_value(false),
                );
                if step(ui, "+") {
                    *dpi = (*dpi + DPI_STEP).min(DPI_MAX);
                }
                let color = if *dpi != device.dpi[i] { ACCENT } else { TEXT };
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(dpi.to_string()).size(20.0).color(color));
                });
            });
        }
    });

    section(ui, |ui| {
        egui::Grid::new("timing")
            .num_columns(2)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                ui.label(lang.pick("Polling rate", "Yoklama hızı"))
                    .on_hover_text(lang.pick("Higher is smoother", "Yüksek değer daha akıcıdır"));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for r in POLLING_RATES {
                        if chip(
                            ui,
                            s.rate_hz == r,
                            &format!("{r} Hz"),
                            egui::vec2(72.0, 32.0),
                        )
                        .clicked()
                        {
                            s.rate_hz = r;
                        }
                    }
                });
                ui.end_row();

                ui.label(lang.pick("Click response", "Tıklama tepkisi"))
                    .on_hover_text(lang.pick(
                        "Lower is faster. Raise it if single clicks register twice.",
                        "Düşük değer daha hızlıdır. Tek tık iki kez algılanıyorsa yükseltin.",
                    ));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.spacing_mut().button_padding.x = 4.0;
                    for d in DEBOUNCE_MS {
                        if chip(
                            ui,
                            s.debounce_ms == d,
                            &format!("{d} ms"),
                            egui::vec2(48.0, 32.0),
                        )
                        .clicked()
                        {
                            s.debounce_ms = d;
                        }
                    }
                });
                ui.end_row();

                ui.label(lang.pick("Angle snapping", "Açı yakalama"))
                    .on_hover_text(lang.pick(
                        "Straightens near-straight movements",
                        "Düze yakın hareketleri düzleştirir",
                    ));
                switch(
                    ui,
                    &mut s.snapping,
                    lang.pick("Angle snapping", "Açı yakalama"),
                );
                ui.end_row();
            });
    });
}
