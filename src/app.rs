use chrono::{Local, NaiveDate};
use eframe::egui;
use rusqlite::Connection;
use std::collections::HashMap;

use crate::{db::habit_repo, models::habit::Habit, views::dashboard::DashboardAction};

pub struct DaylogApp {
    connection: Connection,
    habits: Vec<Habit>,
    log_status: HashMap<i64, bool>,
    description_drafts: HashMap<i64, String>,
    new_habit_name: String,
    new_habit_description: String,
    error: Option<String>,
    current_date: String,
}

impl DaylogApp {
    pub fn new(connection: Connection) -> rusqlite::Result<Self> {
        let habits = habit_repo::list_all(&connection)?;
        let description_drafts = habits
            .iter()
            .map(|habit| (habit.id, habit.description.clone().unwrap_or_default()))
            .collect();
        let current_date = Local::now().format("%Y-%m-%d").to_string();
        // let completed_ids = habit_repo::completed_ids_for_date(&connection, &current_date)?;
        let log_status = habit_repo::log_status_for_date(&connection, &current_date)?;

        Ok(Self {
            connection,
            habits,
            description_drafts,
            new_habit_name: String::new(),
            new_habit_description: String::new(),
            error: None,
            current_date,
            log_status,
        })
    }

    fn load_date(&mut self, date: NaiveDate) {
    let date = date.format("%Y-%m-%d").to_string();

    match habit_repo::log_status_for_date(&self.connection, &date) {
        Ok(log_status) => {
            self.current_date = date;
            self.log_status = log_status;
            self.error = None;
        }
        Err(error) => {
            self.error = Some(format!("Could not load this date: {error}"));
        }
    }
    }

}

impl eframe::App for DaylogApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let action = egui::CentralPanel::default()
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        crate::views::dashboard::show(
                            ui,
                            &self.habits,
                           &self.log_status,
                            &mut self.description_drafts,
                            &mut self.new_habit_name,
                            &mut self.new_habit_description,
                            self.error.as_deref(),
                            &self.current_date,
                            self.current_date == Local::now().format("%Y-%m-%d").to_string(),
                        )
                    })
                    .inner
            })
            .inner;

        let Some(action) = action else {
            return;
        };

        match action {
            DashboardAction::SetCompletion { id, completed } => {
                match habit_repo::set_completed(
                    &self.connection,
                    id,
                    &self.current_date,
                    completed,
                ) {
                    Ok(()) => {
                        if completed {
                            self.log_status.insert(id, completed);
                            self.error = None;
                        } else {
                            self.log_status.remove(&id);
                        }
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(format!("Could not save completion: {error}"));
                    }
                }
            }
            
            DashboardAction::ChangeDate { days } => {
                if let Ok(date) = NaiveDate::parse_from_str(&self.current_date, "%Y-%m-%d") {
                    if let Some(date) = date.checked_add_signed(chrono::Duration::days(days)) {
                        if date <= Local::now().date_naive() {
                            self.load_date(date);
                        }
                    }
                }
            }
            DashboardAction::Today => {
                self.load_date(Local::now().date_naive());
            }

            DashboardAction::Add { name, description } => {
                if name.is_empty() {
                    self.error = Some("Enter a habit name.".to_owned());
                    return;
                }

                match habit_repo::create(&self.connection, &name, description.as_deref()) {
                    Ok(id) => {
                        self.habits.push(Habit {
                            id,
                            name,
                            description: description.clone(),
                            is_active: true,
                        });
                        self.description_drafts
                            .insert(id, description.unwrap_or_default());
                        self.new_habit_name.clear();
                        self.new_habit_description.clear();
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(format!("Could not add habit: {error}"));
                    }
                }
            }
            DashboardAction::SaveDescription { id, description } => {
                match habit_repo::update_description(
                    &self.connection,
                    id,
                    description.as_deref(),
                ) {
                    Ok(()) => {
                        if let Some(habit) = self.habits.iter_mut().find(|habit| habit.id == id) {
                            habit.description = description.clone();
                        }
                        self.description_drafts
                            .insert(id, description.unwrap_or_default());
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(format!("Could not update description: {error}"));
                    }
                }
            }
            DashboardAction::SetActive { id, active } => {
                match habit_repo::set_active(&self.connection, id, active) {
                    Ok(()) => {
                        if let Some(habit) = self.habits.iter_mut().find(|habit| habit.id == id) {
                            habit.is_active = active;
                        }
                        self.error = None;
                    }
                    Err(error) => {
                        self.error = Some(format!("Could not update habit status: {error}"));
                    }
                }
            }
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        crate::views::dashboard::BG.to_normalized_gamma_f32()
    }
}