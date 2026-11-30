use eframe::egui;

#[derive(Default)]
pub struct DaylogApp {
        habits: [bool; 3],
}

impl eframe::App for DaylogApp {
        fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
                crate::views::dashboard::show(ui, &mut self.habits);
        });
        }

        // panel outside
        fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
                crate::views::dashboard::BG.to_normalized_gamma_f32()
        }
}