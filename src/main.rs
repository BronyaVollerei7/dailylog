mod app;
mod db;
mod models;
mod views;

use eframe::egui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let connection = db::connection::open()?;
    let daylog_app = app::DaylogApp::new(connection)?;

    eframe::run_native(
        "Daylog",
        eframe::NativeOptions::default(),
        Box::new(move |cc| {
            cc.egui_ctx.set_theme(egui::ThemePreference::Dark);

            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = views::dashboard::BG;
            visuals.window_fill = views::dashboard::BG;
            cc.egui_ctx.set_visuals_of(egui::Theme::Dark, visuals);

            Ok(Box::new(daylog_app))
        }),
    )?;

    Ok(())
}