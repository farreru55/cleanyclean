use crate::scanner::{Ecosystem, ScanResults, default_ecosystems, scan_recursively};
use eframe::egui;
use std::fs;
use std::path::PathBuf;

pub(crate) struct CleanyApp {
    scan_root: Option<PathBuf>,
    ecosystems: Vec<Ecosystem>,
    scan_results: ScanResults,
    has_scanned: bool,
    status_message: String,
    input_ecosystem_name: String,
    input_target_folders: String,
    input_marker_files: String,
}

impl Default for CleanyApp {
    fn default() -> Self {
        Self {
            scan_root: None,
            ecosystems: default_ecosystems(),
            scan_results: ScanResults::new(),
            has_scanned: false,
            status_message: "Choose a project folder to get started.".to_string(),
            input_ecosystem_name: String::new(),
            input_target_folders: String::new(),
            input_marker_files: String::new(),
        }
    }
}

impl eframe::App for CleanyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let panel_frame = egui::Frame::new()
            .fill(egui::Color32::from_rgb(25, 27, 32))
            .inner_margin(20.0);

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.heading(
                                egui::RichText::new("CleanyClean")
                                    .size(22.0)
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            );
                            ui.label(
                                egui::RichText::new("Project folder cleaner")
                                    .color(egui::Color32::from_rgb(160, 164, 175)),
                            );
                        });

                        ui.add_space(16.0);

                        ui.horizontal(|ui| {
                            if ui.button("Choose folder...").clicked() {
                                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                    self.scan_root = Some(path);
                                    self.scan_results.clear();
                                    self.has_scanned = false;
                                    self.status_message = "Folder ready to scan.".to_string();
                                }
                            }

                            if let Some(path) = &self.scan_root {
                                ui.label(
                                    egui::RichText::new(path.display().to_string())
                                        .color(egui::Color32::from_rgb(145, 190, 235)),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new("No folder selected")
                                        .color(egui::Color32::from_rgb(150, 153, 163)),
                                );
                            }
                        });

                        ui.add_space(18.0);
                        ui.label(
                            egui::RichText::new("Project types")
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        ui.add_space(6.0);

                        egui::Grid::new("ecosystem_grid")
                            .num_columns(2)
                            .spacing([24.0, 7.0])
                            .show(ui, |ui| {
                                for (index, ecosystem) in self.ecosystems.iter_mut().enumerate() {
                                    let label = format!(
                                        "{} ({})",
                                        ecosystem.name,
                                        ecosystem.target_folders.join(", ")
                                    );
                                    ui.checkbox(&mut ecosystem.enabled, label);
                                    if index % 2 == 1 {
                                        ui.end_row();
                                    }
                                }
                            });

                        ui.add_space(8.0);
                        ui.collapsing("Add custom type", |ui| {
                            ui.add_space(4.0);
                            egui::Grid::new("custom_ecosystem_grid")
                                .num_columns(2)
                                .spacing([12.0, 7.0])
                                .show(ui, |ui| {
                                    ui.label("Name");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.input_ecosystem_name)
                                            .hint_text("e.g. Java / Maven"),
                                    );
                                    ui.end_row();

                                    ui.label("Target folders");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.input_target_folders)
                                            .hint_text("Comma-separated, e.g. target, out"),
                                    );
                                    ui.end_row();

                                    ui.label("Marker files (optional; *.ext supported)");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.input_marker_files)
                                            .hint_text("e.g. pom.xml"),
                                    );
                                    ui.end_row();
                                });

                            ui.add_space(8.0);
                            if ui.button("Save type").clicked() {
                                let name = self.input_ecosystem_name.trim().to_string();
                                let target_folders: Vec<String> = self
                                    .input_target_folders
                                    .split(',')
                                    .map(|value| value.trim().to_string())
                                    .filter(|value| !value.is_empty())
                                    .collect();
                                let marker_files: Vec<String> = self
                                    .input_marker_files
                                    .split(',')
                                    .map(|value| value.trim().to_string())
                                    .filter(|value| !value.is_empty())
                                    .collect();

                                if !name.is_empty() && !target_folders.is_empty() {
                                    self.ecosystems.push(Ecosystem {
                                        name: name.clone(),
                                        target_folders,
                                        marker_files,
                                        enabled: true,
                                    });
                                    self.input_ecosystem_name.clear();
                                    self.input_target_folders.clear();
                                    self.input_marker_files.clear();
                                    self.status_message = format!("Added {name}.");
                                } else {
                                    self.status_message =
                                        "Enter a name and at least one target folder.".to_string();
                                }
                            }
                        });

                        ui.add_space(14.0);
                        let scan_button = egui::Button::new(
                            egui::RichText::new("Scan for folders")
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(egui::Color32::from_rgb(55, 105, 190))
                        .corner_radius(5.0)
                        .min_size(egui::vec2(ui.available_width(), 38.0));

                        if ui.add(scan_button).clicked() {
                            if let Some(scan_root) = &self.scan_root {
                                self.scan_results.clear();
                                scan_recursively(
                                    scan_root,
                                    &self.ecosystems,
                                    &mut self.scan_results,
                                );
                                self.has_scanned = true;
                                let total: usize =
                                    self.scan_results.values().map(Vec::len).sum();
                                let folder_word = if total == 1 { "folder" } else { "folders" };
                                self.status_message = if total == 0 {
                                    "Scan complete. No matching folders found.".to_string()
                                } else {
                                    format!("Scan complete. Found {total} {folder_word}.")
                                };
                            } else {
                                self.status_message = "Choose a folder first.".to_string();
                            }
                        }

                        if self.has_scanned {
                            ui.add_space(18.0);
                            ui.separator();
                            ui.add_space(12.0);

                            let folder_count: usize =
                                self.scan_results.values().map(Vec::len).sum();
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Scan results")
                                        .strong()
                                        .color(egui::Color32::WHITE),
                                );
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{folder_count} {} found",
                                        if folder_count == 1 { "folder" } else { "folders" }
                                    ))
                                    .color(egui::Color32::from_rgb(160, 164, 175)),
                                );
                            });
                            ui.add_space(8.0);

                            if self.scan_results.is_empty() {
                                ui.label(
                                    egui::RichText::new("No matching folders in this location.")
                                        .color(egui::Color32::from_rgb(160, 164, 175)),
                                );
                            } else {
                                egui::ScrollArea::vertical()
                                    .max_height(210.0)
                                    .show(ui, |ui| {
                                        for (ecosystem_name, folders) in &mut self.scan_results {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{} ({})",
                                                    ecosystem_name,
                                                    folders.len()
                                                ))
                                                .strong()
                                                .color(egui::Color32::from_rgb(145, 190, 235)),
                                            );

                                            for (path, selected) in folders.iter_mut() {
                                                ui.horizontal(|ui| {
                                                    ui.add_space(12.0);
                                                    ui.checkbox(selected, path.display().to_string());
                                                });
                                            }
                                            ui.add_space(6.0);
                                        }
                                    });

                                let selected_count: usize = self
                                    .scan_results
                                    .values()
                                    .flat_map(|folders| folders.iter())
                                    .filter(|(_, selected)| *selected)
                                    .count();
                                ui.add_space(8.0);
                                let selected_folder_word =
                                    if selected_count == 1 { "folder" } else { "folders" };

                                let delete_button = egui::Button::new(
                                    egui::RichText::new(format!(
                                        "Delete selected {selected_folder_word} ({selected_count})"
                                    ))
                                    .strong()
                                    .color(egui::Color32::WHITE),
                                )
                                .fill(egui::Color32::from_rgb(157, 57, 57))
                                .corner_radius(5.0)
                                .min_size(egui::vec2(ui.available_width(), 36.0));

                                if ui
                                    .add_enabled(selected_count > 0, delete_button)
                                    .clicked()
                                {
                                    let mut deleted_count = 0;
                                    let mut failed_count = 0;

                                    for folders in self.scan_results.values_mut() {
                                        folders.retain(|(path, selected)| {
                                            if *selected {
                                                if fs::remove_dir_all(path).is_ok() {
                                                    deleted_count += 1;
                                                    return false;
                                                }
                                                failed_count += 1;
                                            }
                                            true
                                        });
                                    }

                                    self.scan_results.retain(|_, folders| !folders.is_empty());
                                    self.status_message = if failed_count == 0 {
                                        let folder_word =
                                            if deleted_count == 1 { "folder" } else { "folders" };
                                        format!("Deleted {deleted_count} {folder_word}.")
                                    } else {
                                        let deleted_word =
                                            if deleted_count == 1 { "folder" } else { "folders" };
                                        let failed_word =
                                            if failed_count == 1 { "folder" } else { "folders" };
                                        format!(
                                            "Deleted {deleted_count} {deleted_word}. Could not delete {failed_count} {failed_word}."
                                        )
                                    };
                                }
                            }
                        }

                        ui.add_space(14.0);
                        ui.separator();
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(&self.status_message)
                                .size(13.0)
                                .color(egui::Color32::from_rgb(170, 190, 176)),
                        );
                    });
            });
    }
}
