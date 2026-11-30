mod app;
mod views;

use eframe::egui::{self};

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Daylog",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::ThemePreference::Dark);

            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = views::dashboard::BG;
            visuals.window_fill = views::dashboard::BG;
            cc.egui_ctx.set_visuals_of(egui::Theme::Dark, visuals);

            Ok(Box::new(app::DaylogApp::default()))
        }),
    )
}