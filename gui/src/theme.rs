// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dinler03

//! Colors, sizes and the few custom widgets the interface is built from.

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Margin, RichText, Sense, Stroke, TextStyle,
};

pub const BG: Color32 = Color32::from_rgb(0x15, 0x16, 0x19);
pub const SURFACE: Color32 = Color32::from_rgb(0x1e, 0x20, 0x24);
pub const RAISED: Color32 = Color32::from_rgb(0x2a, 0x2d, 0x33);
pub const HOVER: Color32 = Color32::from_rgb(0x35, 0x39, 0x41);
pub const LINE: Color32 = Color32::from_rgb(0x32, 0x35, 0x3c);
pub const TEXT: Color32 = Color32::from_rgb(0xee, 0xef, 0xf1);
pub const MUTED: Color32 = Color32::from_rgb(0x9a, 0xa0, 0xaa);
pub const ACCENT: Color32 = Color32::from_rgb(0xf5, 0xb3, 0x26);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x1b, 0x15, 0x05);
pub const DANGER: Color32 = Color32::from_rgb(0xf2, 0x7a, 0x6b);
pub const OK: Color32 = Color32::from_rgb(0x7c, 0xce, 0x8a);

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Small, FontId::proportional(12.5)),
            (TextStyle::Body, FontId::proportional(15.0)),
            (TextStyle::Button, FontId::proportional(15.0)),
            (TextStyle::Monospace, FontId::monospace(14.0)),
            (TextStyle::Heading, FontId::proportional(20.0)),
        ]
        .into();
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 8.0);
        s.spacing.interact_size.y = 32.0;
        s.spacing.slider_rail_height = 6.0;
        s.interaction.selectable_labels = false;

        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = SURFACE;
        v.extreme_bg_color = RAISED;
        v.error_fg_color = DANGER;
        v.selection.bg_fill = ACCENT;
        v.selection.stroke = Stroke::new(1.0, ON_ACCENT);
        v.slider_trailing_fill = true;
        let radius = CornerRadius::same(8);
        for (w, fill, stroke) in [
            (&mut v.widgets.noninteractive, SURFACE, LINE),
            (&mut v.widgets.inactive, RAISED, Color32::TRANSPARENT),
            (&mut v.widgets.hovered, HOVER, MUTED),
            (&mut v.widgets.active, HOVER, ACCENT),
            (&mut v.widgets.open, HOVER, LINE),
        ] {
            w.corner_radius = radius;
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.bg_stroke = Stroke::new(1.0, stroke);
            w.fg_stroke.color = TEXT;
        }
        v.widgets.noninteractive.fg_stroke.color = TEXT;
    });
}

pub fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(16, 10))
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(MUTED).size(13.0)
}

pub fn title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(16.0).color(TEXT));
}

/// A button that stays filled with the accent while it is the chosen one.
pub fn chip(ui: &mut egui::Ui, chosen: bool, text: &str, size: egui::Vec2) -> egui::Response {
    let label = RichText::new(text).color(if chosen { ON_ACCENT } else { TEXT });
    let mut button = egui::Button::new(label).min_size(size);
    if chosen {
        button = button.fill(ACCENT);
    }
    ui.add(button)
}

pub fn primary(ui: &mut egui::Ui, enabled: bool, text: &str) -> egui::Response {
    let button = egui::Button::new(RichText::new(text).color(ON_ACCENT))
        .fill(ACCENT)
        .min_size(egui::vec2(120.0, 36.0));
    ui.add_enabled(enabled, button)
}

/// An on/off switch.
pub fn switch(ui: &mut egui::Ui, on: &mut bool, name: &str) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(egui::vec2(44.0, 24.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, *on, name));
    let t = ui.ctx().animate_bool(response.id, *on);
    let p = ui.painter();
    p.rect_filled(rect, 12.0, if *on { ACCENT } else { HOVER });
    if response.has_focus() {
        p.rect_stroke(
            rect.expand(2.0),
            14.0,
            Stroke::new(1.5, TEXT),
            egui::StrokeKind::Outside,
        );
    }
    let x = egui::lerp((rect.left() + 12.0)..=(rect.right() - 12.0), t);
    p.circle_filled(
        egui::pos2(x, rect.center().y),
        9.0,
        if *on { ON_ACCENT } else { TEXT },
    );
    response
}
