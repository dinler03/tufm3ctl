// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dinler03

//! An original top-view drawing of the mouse: live light preview and clickable buttons.

use crate::theme::*;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Shape, Stroke, pos2};
use tufm3ctl::proto::{BUTTONS, Led, LedMode, NUM_BUTTONS};

/// Drawing coordinates; scaled to whatever space is available.
const SIZE: egui::Vec2 = egui::vec2(260.0, 420.0);

const SHELL: Color32 = Color32::from_rgb(0x23, 0x25, 0x2a);
const PART: Color32 = Color32::from_rgb(0x30, 0x33, 0x39);
const PART_HOVER: Color32 = Color32::from_rgb(0x45, 0x49, 0x52);
const EDGE: Color32 = Color32::from_rgb(0x4a, 0x4e, 0x57);

/// The color the mouse itself would show at time `t` (seconds).
pub fn light(led: &Led, t: f64) -> Color32 {
    let [r, g, b] = led.rgb;
    let base = match led.mode {
        LedMode::Cycle | LedMode::Rainbow => {
            egui::ecolor::Hsva::new((t / 6.0).fract() as f32, 0.85, 1.0, 1.0).into()
        }
        _ => Color32::from_rgb(r, g, b),
    };
    let pulse = match led.mode {
        LedMode::Breathing => 0.55 - 0.45 * (t * std::f64::consts::TAU / 3.2).cos(),
        _ => 1.0,
    };
    let k = (pulse as f32) * f32::from(led.brightness) / 100.0;
    PART.lerp_to_gamma(base, k)
}

pub fn animated(mode: LedMode) -> bool {
    matches!(mode, LedMode::Breathing | LedMode::Cycle | LedMode::Rainbow)
}

/// Right half of the shell from nose to tail; the left half mirrors it.
const HALF: [(f32, f32); 11] = [
    (130.0, 10.0),
    (168.0, 14.0),
    (196.0, 32.0),
    (212.0, 70.0),
    (217.0, 130.0),
    (218.0, 200.0),
    (226.0, 270.0),
    (225.0, 325.0),
    (207.0, 375.0),
    (172.0, 405.0),
    (130.0, 413.0),
];

fn outline() -> Vec<(f32, f32)> {
    let mirrored = HALF[1..HALF.len() - 1]
        .iter()
        .rev()
        .map(|&(x, y)| (260.0 - x, y));
    HALF.iter().copied().chain(mirrored).collect()
}

struct View {
    origin: Pos2,
    scale: f32,
}

impl View {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        self.origin + egui::vec2(x, y) * self.scale
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_max(self.p(x, y), self.p(x + w, y + h))
    }

    fn poly(&self, points: &[(f32, f32)], fill: Color32, stroke: Stroke) -> Shape {
        let pts = points.iter().map(|&(x, y)| self.p(x, y)).collect();
        Shape::convex_polygon(pts, fill, stroke)
    }
}

/// Draws the mouse into the remaining space. Returns the button that was clicked, if any.
pub fn show(
    ui: &mut egui::Ui,
    led: &Led,
    selected: Option<usize>,
    changed: [bool; NUM_BUTTONS],
    names: [String; NUM_BUTTONS],
    height: f32,
) -> (Option<usize>, Option<usize>) {
    let scale = (ui.available_width() / SIZE.x)
        .min(height / SIZE.y)
        .max(0.4);
    let (area, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), SIZE.y * scale),
        Sense::hover(),
    );
    let v = View {
        origin: pos2(area.center().x - SIZE.x * scale / 2.0, area.top()),
        scale,
    };
    let time = ui.input(|i| i.time);
    let color = light(led, time);

    // Hit areas, in the order of `BUTTONS`: left, right, middle, back, forward, dpi, wheel up, wheel down.
    let hit: [Rect; NUM_BUTTONS] = [
        v.rect(50.0, 20.0, 62.0, 170.0),
        v.rect(148.0, 20.0, 62.0, 170.0),
        v.rect(116.0, 68.0, 28.0, 60.0),
        v.rect(30.0, 222.0, 28.0, 54.0),
        v.rect(30.0, 162.0, 28.0, 54.0),
        v.rect(116.0, 162.0, 28.0, 32.0),
        v.rect(116.0, 40.0, 28.0, 24.0),
        v.rect(116.0, 132.0, 28.0, 24.0),
    ];
    let mut clicked = None;
    let mut hovered = None;
    for (i, rect) in hit.iter().enumerate() {
        let r = ui.interact(*rect, ui.scope_id().with(("part", i)), Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, BUTTONS[i].0));
        if r.hovered() || r.has_focus() {
            hovered = Some(i);
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if r.clicked() {
            clicked = Some(i);
        }
        r.on_hover_text(&names[i]);
    }

    let p = ui.painter();
    let fill = |i: usize| {
        if selected == Some(i) {
            ACCENT
        } else if hovered == Some(i) {
            PART_HOVER
        } else {
            PART
        }
    };
    let edge = Stroke::new(1.0, EDGE);

    // Shell.
    p.add(v.poly(&outline(), SHELL, Stroke::new(1.5, EDGE)));

    // Left and right click plates.
    let left = [
        (127.0, 16.0),
        (93.0, 19.0),
        (66.0, 37.0),
        (53.0, 72.0),
        (48.0, 130.0),
        (47.0, 192.0),
        (127.0, 204.0),
    ];
    let right = left.map(|(x, y)| (260.0 - x, y));
    p.add(v.poly(&left, fill(0), edge));
    let mut right_cw = right.to_vec();
    right_cw.reverse();
    p.add(v.poly(&right_cw, fill(1), edge));

    // Wheel channel, wheel, scroll arrows and DPI button.
    p.rect_filled(v.rect(112.0, 36.0, 36.0, 124.0), 16.0 * scale, SHELL);
    p.rect_filled(v.rect(118.0, 68.0, 24.0, 60.0), 10.0 * scale, fill(2));
    let rib = if selected == Some(2) { ON_ACCENT } else { EDGE };
    for y in [80.0, 90.0, 100.0, 110.0] {
        p.line_segment(
            [v.p(122.0, y), v.p(138.0, y)],
            Stroke::new(2.0 * scale, rib),
        );
    }
    for (i, tip, base) in [(6usize, 46.0, 60.0), (7, 150.0, 136.0)] {
        p.add(v.poly(&[(130.0, tip), (139.0, base), (121.0, base)], fill(i), edge));
    }
    p.rect_filled(v.rect(118.0, 164.0, 24.0, 28.0), 8.0 * scale, fill(5));

    // Side buttons.
    for i in [3, 4] {
        p.rect_filled(
            hit[i].shrink2(egui::vec2(6.0, 2.0) * scale),
            8.0 * scale,
            fill(i),
        );
        p.rect_stroke(
            hit[i].shrink2(egui::vec2(6.0, 2.0) * scale),
            8.0 * scale,
            edge,
            egui::StrokeKind::Inside,
        );
    }

    // The light on the palm rest: a soft spill, then the three lit bars.
    let strength = f32::from(led.brightness) / 100.0;
    for step in (1..=24).rev() {
        let radius = (20.0 + step as f32 * 2.5) * scale;
        p.circle_filled(
            v.p(130.0, 318.0),
            radius,
            color.gamma_multiply(0.012 * strength),
        );
    }
    for k in [-1.0, 0.0, 1.0] {
        let x = 130.0 + k * 24.0;
        p.add(v.poly(
            &[
                (x - 2.0, 292.0),
                (x + 12.0, 292.0),
                (x + 2.0, 344.0),
                (x - 12.0, 344.0),
            ],
            color,
            Stroke::NONE,
        ));
    }

    // Unapplied changes get a dot next to the part.
    let dots = [
        (70.0, 110.0),
        (190.0, 110.0),
        (152.0, 98.0),
        (24.0, 249.0),
        (24.0, 189.0),
        (152.0, 178.0),
        (152.0, 52.0),
        (152.0, 144.0),
    ];
    for (i, (x, y)) in dots.into_iter().enumerate() {
        if changed[i] {
            p.circle_filled(v.p(x, y), 4.0 * scale, ACCENT);
        }
    }
    (clicked, hovered)
}
