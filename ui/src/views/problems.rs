//! When nothing can render: the engine's own sentences and a way out. No other view shows then.

use eframe::egui::{self, RichText};
use serde_json::json;

use crate::App;
use crate::theme::{self, TEXT};
use crate::views;

impl App {
    pub fn problems(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::no_frame().frame(egui::Frame::new().inner_margin(egui::Margin::same(16))).show(ui, |ui| {
            theme::card().show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.vertical_centered(|ui| {
                    ui.set_max_width(560.0);
                    ui.add_space(ui.available_height() * 0.22);
                    let (title, lines): (&str, Vec<String>) = match (&self.engine, &self.info_error, &self.info) {
                        (None, _, _) => (
                            "The engine was not found",
                            vec![
                                "WaveForm looks for its engine (the stviz folder and its Python) beside WaveForm.exe. Choose the folder that holds it.".into(),
                            ],
                        ),
                        (_, Some(error), _) => ("The engine did not answer", vec![error.clone()]),
                        (_, None, Some(info)) => ("Nothing can be made yet", info.problems.clone()),
                        (_, None, None) => ("Starting the engine", vec!["Reading the songs and the looks.".into()]),
                    };
                    ui.label(RichText::new(title).font(theme::semibold(theme::HEADING)).color(TEXT));
                    ui.add_space(8.0);
                    for line in &lines {
                        ui.label(RichText::new(line).color(theme::QUIET));
                    }
                    if self.loading {
                        ui.add_space(12.0);
                        ui.spinner();
                        return;
                    }
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        let songs_missing =
                            self.info.as_ref().is_some_and(|i| i.problems.iter().any(|p| p.contains("songs folder") || p.starts_with("No songs")));
                        let settings_damaged = self.info_error.as_ref().is_some_and(|e| e.contains("user.json"));
                        let width = if self.engine.is_none() || songs_missing || settings_damaged { 330.0 } else { 120.0 };
                        ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
                        if views::button(ui, "Try again").clicked() {
                            let ctx = ui.ctx().clone();
                            self.connect(&ctx);
                        }
                        if settings_damaged
                            && views::button(ui, "Reset the settings")
                                .on_hover_text("Every setting back to the defaults. The damaged file is kept as user.damaged.json.")
                                .clicked()
                        {
                            self.loading = true;
                            self.settings = json!({});
                            self.settings_dirty = Some(std::time::Instant::now());
                            self.save_settings_now();
                        }
                        if self.engine.is_none()
                            && views::button(ui, "Choose the engine folder…").clicked()
                            && let Some(folder) = rfd::FileDialog::new().set_title("The folder with stviz and its Python").pick_folder()
                        {
                            self.engine_folder = Some(folder);
                            let ctx = ui.ctx().clone();
                            self.connect(&ctx);
                        }
                        if songs_missing
                            && views::button(ui, "Choose the songs folder…").clicked()
                            && let Some(folder) = rfd::FileDialog::new().set_title("The folder with the songs").pick_folder()
                        {
                            self.set_setting(&["songs_dir"], json!(folder.display().to_string()));
                        }
                    });
                });
            });
        });
    }
}
