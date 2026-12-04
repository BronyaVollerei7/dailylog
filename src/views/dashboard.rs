use crate::models::habit::Habit;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, RichText, Sense, Shape, Stroke,
    vec2,
};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

// Midnight theme
pub const BG: Color32 = Color32::from_rgb(0x0B, 0x10, 0x20);
const INPUT_BG: Color32 = Color32::from_rgb(0x0E, 0x14, 0x27);
const CARD: Color32 = Color32::from_rgb(0x13, 0x1A, 0x2E);
const CARD_HOVER: Color32 = Color32::from_rgb(0x1A, 0x23, 0x3F);
const BORDER: Color32 = Color32::from_rgb(0x23, 0x2E, 0x4D);
const TEXT: Color32 = Color32::from_rgb(0xE6, 0xEB, 0xF5);
const MUTED: Color32 = Color32::from_rgb(0x85, 0x90, 0xAB);
const ACCENT: Color32 = Color32::from_rgb(0x8F, 0xA8, 0xFF);
const MOON: Color32 = Color32::from_rgb(0xF2, 0xD3, 0x8A);
const DANGER: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x8A);

const CONTENT_WIDTH: f32 = 560.0;

pub enum DashboardAction {
    Add {
        name: String,
        description: Option<String>,
    },
    SaveDescription {
        id: i64,
        description: Option<String>,
    },
    SetActive {
        id: i64,
        active: bool,
    },
    SetCompletion {
        id: i64,
        completed: bool,
    },
    ChangeDate {
        days: i64,
    },
    Today,
}

/// theme apply
pub fn apply_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(10.0, 10.0);
        style.spacing.button_padding = vec2(14.0, 8.0);
        style.spacing.interact_size.y = 34.0;

        let v = &mut style.visuals;
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.extreme_bg_color = INPUT_BG; // background TextEdit
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT.linear_multiply(0.35);
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        v.hyperlink_color = ACCENT;

        let radius = CornerRadius::same(10);
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = radius;
        }

        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        v.widgets.inactive.bg_fill = CARD_HOVER;
        v.widgets.inactive.weak_bg_fill = CARD_HOVER;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        v.widgets.hovered.bg_fill = BORDER;
        v.widgets.hovered.weak_bg_fill = BORDER;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT.linear_multiply(0.6));
        v.widgets.active.bg_fill = BORDER;
        v.widgets.active.weak_bg_fill = BORDER;
        v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    });
}

pub fn show(
    ui: &mut egui::Ui,
    habits: &[Habit],
    log_status: &HashMap<i64, bool>,    
    description_drafts: &mut HashMap<i64, String>,
    new_habit_name: &mut String,
    new_habit_description: &mut String,
    error: Option<&str>,
    selected_date: &str,
    is_today: bool,
) -> Option<DashboardAction> {
    paint_stars(ui);

    ui.vertical_centered(|ui| {
        ui.set_max_width(CONTENT_WIDTH);
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            content(
                ui,
                habits,
                log_status,
                description_drafts,
                new_habit_name,
                new_habit_description,
                error,
                selected_date,
                is_today,
            )
        })
        .inner
    })
    .inner
}

fn content(
    ui: &mut egui::Ui,
    habits: &[Habit],
    log_status: &HashMap<i64, bool>,
    description_drafts: &mut HashMap<i64, String>,
    new_habit_name: &mut String,
    new_habit_description: &mut String,
    error: Option<&str>,
    selected_date: &str,
    is_today: bool,
) -> Option<DashboardAction> {
    let mut action = None;

    let total = habits.iter().filter(|h| h.is_active).count();
    let completed = habits
        .iter()
        .filter(|h| h.is_active && log_status.get(&h.id) == Some(&true))
        .count();
    let frac = if total == 0 { 0.0 } else { completed as f32 / total as f32 };
    let all_done = total > 0 && completed == total;
    let tint = if all_done { MOON } else { ACCENT };

    // ---------- Header ----------
    ui.add_space(28.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("Daylog").size(30.0).strong().color(TEXT));
        ui.label(RichText::new(status_text(completed, total)).size(14.5).color(MUTED));
    });

    if total > 0 {
        ui.add_space(8.0);
        ui.vertical_centered(|ui| {
            progress_ring(ui, frac, completed, total, 190.0, tint);
        });
    }
    ui.add_space(14.0);

    // date nav 
    ui.horizontal(|ui| {
        if ui.button("← Previous").clicked() {
            action = Some(DashboardAction::ChangeDate { days: -1 });
        }

        ui.label(selected_date);

        if ui.button("Today").clicked() {
            action = Some(DashboardAction::Today);
        }

        if ui.add_enabled(!is_today, egui::Button::new("Next →")).clicked() {
            action = Some(DashboardAction::ChangeDate { days: 1 });
        }
    });

    // add habit
    card(ui, |ui| {
        section_title(ui, "New habit", None);

        ui.add(
            egui::TextEdit::singleline(new_habit_name)
                .hint_text("Habit name")
                .desired_width(f32::INFINITY)
                .margin(vec2(10.0, 8.0)),
        );
        ui.add(
            egui::TextEdit::multiline(new_habit_description)
                .hint_text("Description (optional)")
                .desired_width(f32::INFINITY)
                .desired_rows(2)
                .margin(vec2(10.0, 8.0)),
        );

        ui.horizontal(|ui| {
            let can_add = !new_habit_name.trim().is_empty();
            let btn = egui::Button::new(RichText::new("+  Add habit").strong().color(BG))
                .fill(ACCENT)
                .stroke(Stroke::NONE)
                .corner_radius(10.0);

            if ui.add_enabled(can_add, btn).clicked() {
                let description = new_habit_description.trim().to_owned();
                action = Some(DashboardAction::Add {
                    name: new_habit_name.trim().to_owned(),
                    description: (!description.is_empty()).then_some(description),
                });
            }

            if let Some(error) = error {
                ui.label(RichText::new(error).color(DANGER));
            }
        });
    });

    // active 
    ui.add_space(14.0);
    card(ui, |ui| {
        section_title(ui, "Today", Some(format!("{completed}/{total}")));

        if total == 0 {
            empty_state(ui, "Belum ada habit aktif. Tambahkan satu di atas.");
        }

        for habit in habits.iter().filter(|h| h.is_active) {
            let was_done = log_status.get(&habit.id) == Some(&true);
            let mut done = was_done;
            habit_row(ui, &habit.name, habit.description.as_deref(), &mut done, tint);

            if done != was_done {
                action = Some(DashboardAction::SetCompletion {
                    id: habit.id,
                    completed: done,
                });
            }

            egui::CollapsingHeader::new(RichText::new("Edit").size(12.5).color(MUTED))
                .id_salt(("edit", habit.id))
                .show(ui, |ui| {
                    let draft = description_drafts
                        .entry(habit.id)
                        .or_insert_with(|| habit.description.clone().unwrap_or_default());

                    ui.add(
                        egui::TextEdit::singleline(draft)
                            .hint_text("Description (optional)")
                            .desired_width(f32::INFINITY)
                            .margin(vec2(10.0, 8.0)),
                    );

                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            let description = draft.trim().to_owned();
                            action = Some(DashboardAction::SaveDescription {
                                id: habit.id,
                                description: (!description.is_empty()).then_some(description),
                            });
                        }

                        let archive = egui::Button::new(RichText::new("Archive").color(DANGER))
                            .fill(Color32::TRANSPARENT);
                        if ui.add(archive).clicked() {
                            action = Some(DashboardAction::SetActive {
                                id: habit.id,
                                active: false,
                            });
                        }
                    });
                });

            ui.add_space(2.0);
        }
    });

    // archived 
    let archived: Vec<_> = habits.iter().filter(|h| !h.is_active).collect();
    if !archived.is_empty() {
        ui.add_space(14.0);
        card(ui, |ui| {
            section_title(ui, "Archived", Some(archived.len().to_string()));

            for habit in archived {
                ui.horizontal(|ui| {
                    if let Some(done) = log_status.get(&habit.id) {
                            ui.label(if *done {
                                "Done on this date"
                            } else {
                                "Not done on this date"
                            });
                        }
                    ui.label(RichText::new(&habit.name).color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Restore").clicked() {
                            action = Some(DashboardAction::SetActive {
                                id: habit.id,
                                active: true,
                            });
                        }
                    });
                });
            }
        });
    }

    ui.add_space(32.0);
    action
}

fn status_text(completed: usize, total: usize) -> &'static str {
    if total == 0 {
        "Tambahkan habit pertamamu untuk mulai."
    } else if completed == total {
        "All done. Rest well tonight."
    } else if completed == 0 {
        "Start with one small habit."
    } else {
        "Keep going, you're on your way."
    }
}

// block
fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(16.0)
        .inner_margin(18.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

fn section_title(ui: &mut egui::Ui, title: &str, badge: Option<String>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(17.0).strong().color(TEXT));
        if let Some(badge) = badge {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(badge).size(13.0).color(MUTED));
            });
        }
    });
    ui.add_space(2.0);
}

fn empty_state(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.0);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("☾").size(26.0).color(BORDER));
        ui.label(RichText::new(text).size(13.5).color(MUTED));
    });
    ui.add_space(6.0);
}

/// small star
fn paint_stars(ui: &egui::Ui) {
    let rect = ui.max_rect();
    let painter = ui.painter();
    let mut seed: u32 = 0x9E37_79B9;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed % 10_000) as f32 / 10_000.0
    };

    for _ in 0..45 {
        let x = rect.left() + next() * rect.width();
        let y = rect.top() + next() * 420.0;
        let r = 0.6 + next() * 1.2;
        let a = (40.0 + next() * 90.0) as u8;
        painter.circle_filled(
            egui::pos2(x, y),
            r,
            Color32::from_rgba_unmultiplied(0xE6, 0xEB, 0xF5, a),
        );
    }
}

/// Progress ring
fn progress_ring(
    ui: &mut egui::Ui,
    frac: f32,
    completed: usize,
    total: usize,
    size: f32,
    tint: Color32,
) {
    let frac = ui.ctx().animate_value_with_time(
        ui.make_persistent_id("progress_ring"),
        frac,
        0.45,
    );

    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let w = 12.0;
    let radius = size / 2.0 - 24.0;

    // soft glow ring
    painter.circle_filled(
        center,
        radius + 6.0,
        Color32::from_rgba_unmultiplied(tint.r(), tint.g(), tint.b(), 8),
    );
    painter.circle_stroke(center, radius, Stroke::new(w, BORDER));

    if frac > 0.001 {
        let steps = ((frac * 120.0) as usize).max(2);
        let points: Vec<_> = (0..=steps)
            .map(|i| {
                let a = -PI / 2.0 + TAU * frac * (i as f32 / steps as f32);
                center + vec2(a.cos(), a.sin()) * radius
            })
            .collect();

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
        FontId::proportional(40.0),
        TEXT,
    );
    painter.text(
        center + vec2(0.0, 26.0),
        Align2::CENTER_CENTER,
        "habits done",
        FontId::proportional(13.0),
        MUTED,
    );
}

fn habit_row(
    ui: &mut egui::Ui,
    name: &str,
    description: Option<&str>,
    done: &mut bool,
    tint: Color32,
) {
    let height = if description.is_some() { 58.0 } else { 48.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if resp.clicked() {
        *done = !*done;
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let painter = ui.painter_at(rect);
    if resp.hovered() {
        painter.rect_filled(rect, 10.0, CARD_HOVER);
    }

    // checkbox
    let box_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 24.0, rect.center().y),
        vec2(24.0, 24.0),
    );
    if *done {
        painter.rect_filled(box_rect, 8.0, tint);
        let c = box_rect.center();
        painter.add(Shape::line(
            vec![c + vec2(-5.5, 0.0), c + vec2(-1.5, 4.5), c + vec2(6.0, -4.5)],
            Stroke::new(2.6, BG),
        ));
    } else {
        painter.rect_stroke(box_rect, 8.0, Stroke::new(1.6, MUTED), egui::StrokeKind::Inside);
    }

    // text
    let text_x = box_rect.right() + 16.0;
    let name_color = if *done { MUTED } else { TEXT };
    let name_y = if description.is_some() {
        rect.center().y - 9.0
    } else {
        rect.center().y
    };

    let name_rect = painter.text(
        egui::pos2(text_x, name_y),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(16.0),
        name_color,
    );

    // done line
    if *done {
        painter.line_segment(
            [
                egui::pos2(name_rect.left(), name_rect.center().y),
                egui::pos2(name_rect.right(), name_rect.center().y),
            ],
            Stroke::new(1.2, MUTED),
        );
    }

    if let Some(desc) = description {
        painter.text(
            egui::pos2(text_x, rect.center().y + 12.0),
            Align2::LEFT_CENTER,
            desc,
            FontId::proportional(12.5),
            MUTED,
        );
    }
}