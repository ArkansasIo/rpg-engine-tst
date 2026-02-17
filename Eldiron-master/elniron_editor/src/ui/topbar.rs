use crate::state::project::ProjectState;
use eframe::egui;

pub fn draw_topbar(ctx: &egui::Context, project: &mut ProjectState, status_text: &mut String) {
    egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                for action in ["New Project", "Open", "Save All", "Export", "Package"] {
                    if ui.button(action).clicked() {
                        *status_text = format!("File > {action} (stub)");
                        ui.close_menu();
                    }
                }
            });

            ui.menu_button("Edit", |ui| {
                for action in ["Undo", "Redo", "Preferences", "Editor Settings"] {
                    if ui.button(action).clicked() {
                        *status_text = format!("Edit > {action} (stub)");
                        ui.close_menu();
                    }
                }
            });

            ui.menu_button("Window", |ui| {
                for action in ["Reset Layout", "Open Panels", "Workspace Presets"] {
                    if ui.button(action).clicked() {
                        *status_text = format!("Window > {action} (stub)");
                        ui.close_menu();
                    }
                }
            });

            ui.menu_button("Tools", |ui| {
                for action in ["Worldgen", "QuestGraph", "PixelMap", "MMO Ops"] {
                    if ui.button(action).clicked() {
                        *status_text = format!("Tools > {action} (stub)");
                        ui.close_menu();
                    }
                }
            });

            ui.menu_button("Build", |ui| {
                for action in ["Build Lighting", "Build Nav", "Build Data"] {
                    if ui.button(action).clicked() {
                        *status_text = format!("Build > {action} (stub)");
                        ui.close_menu();
                    }
                }
            });

            ui.menu_button("Play", |ui| {
                for action in ["Play In Editor", "Simulate", "Network Preview"] {
                    if ui.button(action).clicked() {
                        *status_text = format!("Play > {action} (stub)");
                        ui.close_menu();
                    }
                }
            });

            ui.menu_button("Help", |ui| {
                for action in ["Docs", "Keybinds", "Console", "Report Bug"] {
                    if ui.button(action).clicked() {
                        *status_text = format!("Help > {action} (stub)");
                        ui.close_menu();
                    }
                }
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("ELNIRON").strong());
                ui.separator();
                ui.label("Project: ElnironProject");
                ui.separator();
                ui.label("SCM: Connected");
                ui.separator();

                for btn in ["Content", "Marketplace", "Settings", "Blueprints", "Cinematics", "Build"] {
                    if ui.button(btn).clicked() {
                        *status_text = format!("Toolbar > {btn} (stub)");
                    }
                }

                ui.separator();
                for btn in ["Play", "Simulate", "Eject"] {
                    if ui.button(btn).clicked() {
                        *status_text = format!("Toolbar > {btn} (stub)");
                    }
                }

                egui::ComboBox::from_id_source("platform_combo")
                    .selected_text("PC")
                    .show_ui(ui, |ui| {
                        for p in ["PC", "Dedicated Server", "PS5", "XSX"] {
                            if ui.selectable_label(false, p).clicked() {
                                *status_text = format!("Platform set: {p}");
                            }
                        }
                    });

                egui::ComboBox::from_id_source("profile_combo")
                    .selected_text("Profile")
                    .show_ui(ui, |ui| {
                        for p in ["Perf HUD", "Net Graph", "Tick Debug"] {
                            if ui.selectable_label(false, p).clicked() {
                                *status_text = format!("Profile view: {p}");
                            }
                        }
                    });
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(project.project_name.clone());
            });
        });
    });
}
