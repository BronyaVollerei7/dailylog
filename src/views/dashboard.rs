use eframe::egui::{self, Align2, Color32, FontId, RichText, Sense, Shape, Stroke, vec2};
use std::f32::consts::{PI, TAU};

// Midnight pallete
pub const BG: Color32 = Color32::from_rgb(0x0B, 0x10, 0x20); // navy
const CARD: Color32 = Color32::from_rgb(0x13, 0x1A, 0x2E); // card 
const CARD_HOVER: Color32 = Color32::from_rgb(0x1A, 0x23, 0x3F);
const BORDER: Color32 = Color32::from_rgb(0x23, 0x2E, 0x4D);
const TEXT: Color32 = Color32::from_rgb(0xE6, 0xEB, 0xF5);
const MUTED: Color32 = Color32::from_rgb(0x85, 0x90, 0xAB);
const ACCENT: Color32 = Color32::from_rgb(0x8F, 0xA8, 0xFF); // accent
const MOON: Color32 = Color32::from_rgb(0xF2, 0xD3, 0x8A); // gold pale

const HABITS: [&str; 3] = ["Drink water", "Exercise", "Read a book"];

pub fn show(ui: &mut egui::Ui, habits: &mut [bool; 3]) {
    let total = habits.len();
    let completed = habits.iter().filter(|&&d| d).count();
    let frac = completed as f32 / total as f32;
    let tint = if completed == total { MOON } else { ACCENT };

    ui.add_space(20.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("Daylog").size(26.0).strong().color(TEXT));
        ui.label(RichText::new(status_text(completed, total)).color(MUTED));
    });
    ui.add_space(24.0);

    ui.vertical_centered(|ui| {
        progress_ring(ui, frac, completed, total, 180.0, tint);
    });
    ui.add_space(24.0);

    card(ui, |ui| {
        ui.label(RichText::new("Today's habits").size(18.0).strong().color(TEXT));
        ui.label(RichText::new("Tap a habit to mark it done.").color(MUTED));
        ui.add_space(8.0);

        for (i, (done, name)) in habits.iter_mut().zip(HABITS).enumerate() {
            if i > 0 {
                ui.add(egui::Separator::default().spacing(2.0));
            }
            habit_row(ui, name, done, tint);
        }
    });
}

fn status_text(completed: usize, total: usize) -> &'static str {
    match completed {
        0 => "Start with one small habit.",
        c if c == total => "All done. Rest well tonight.",
        _ => "Keep going, you're on your way.",
    }
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .inner_margin(16.0)
        .show(ui, |ui| {
            ui.visuals_mut().widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
            ui.set_width(ui.available_width());
            add(ui);
        });
}

/// glow ring soft 
fn progress_ring(
    ui: &mut egui::Ui,
    frac: f32,
    completed: usize,
    total: usize,
    size: f32,
    tint: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let w = 12.0;
    let radius = size / 2.0 - 20.0;

    painter.circle_stroke(center, radius, Stroke::new(w, BORDER));

    if frac > 0.0 {
        let steps = ((frac * 120.0) as usize).max(2);
        let points: Vec<_> = (0..=steps)
            .map(|i| {
                let a = -PI / 2.0 + TAU * frac * (i as f32 / steps as f32);
                center + vec2(a.cos(), a.sin()) * radius
            })
            .collect();
        
        // effect glow ring
        for (extra, alpha) in [(18.0, 14), (12.0, 24), (6.0, 40)] {
            let glow = Color32::from_rgba_unmultiplied(tint.r(), tint.g(), tint.b(), alpha);
            painter.add(Shape::line(points.clone(), Stroke::new(w + extra, glow)));
        }
        painter.add(Shape::line(points, Stroke::new(w, tint)));
    }

    painter.text(
        center - vec2(0.0, 8.0),
        Align2::CENTER_CENTER,
        format!("{completed}/{total}"),
        FontId::proportional(38.0),
        TEXT,
    );
    painter.text(
        center + vec2(0.0, 24.0),
        Align2::CENTER_CENTER,
        "habits done",
        FontId::proportional(13.0),
        MUTED,
    );
}

fn habit_row(ui: &mut egui::Ui, name: &str, done: &mut bool, tint: Color32) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
    if resp.clicked() {
        *done = !*done;
    }

    let painter = ui.painter_at(rect);
    if resp.hovered() {
        painter.rect_filled(rect, 8.0, CARD_HOVER);
    }

    let box_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 22.0, rect.center().y),
        vec2(22.0, 22.0),
    );
    if *done {
        painter.rect_filled(box_rect, 7.0, tint);
        let c = box_rect.center();
        painter.add(Shape::line(
            vec![c + vec2(-5.0, 0.0), c + vec2(-1.5, 4.0), c + vec2(5.5, -4.0)],
            Stroke::new(2.4, BG),
        ));
    } else {
        painter.rect_stroke(box_rect, 7.0, Stroke::new(1.5, MUTED), egui::StrokeKind::Inside);
    }

    painter.text(
        egui::pos2(box_rect.right() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(16.0),
        if *done { MUTED } else { TEXT },
    );
}