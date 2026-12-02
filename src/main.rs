mod app;
mod db;
mod models;
mod views;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let connection = db::connection::open()?;
    let daylog_app = app::DaylogApp::new(connection)?;

    eframe::run_native(
        "Daylog",
        eframe::NativeOptions::default(),
        Box::new(move |cc| {
            views::dashboard::apply_theme(&cc.egui_ctx);
            Ok(Box::new(daylog_app))
        }),
    )?;

    Ok(())
}