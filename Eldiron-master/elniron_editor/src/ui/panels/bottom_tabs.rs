use crate::state::project::ProjectState;
use eframe::egui;

pub fn draw(ui: &mut egui::Ui, project: &mut ProjectState, status: &mut String) {
    ui.horizontal(|ui| {
        if ui
            .selectable_label(project.active_bottom_tab == 0, "Content Drawer")
            .clicked()
        {
            project.active_bottom_tab = 0;
        }
        if ui
            .selectable_label(project.active_bottom_tab == 1, "Output Log")
            .clicked()
        {
            project.active_bottom_tab = 1;
        }
        if ui
            .selectable_label(project.active_bottom_tab == 2, "Message Log")
            .clicked()
        {
            project.active_bottom_tab = 2;
        }
        if ui
            .selectable_label(project.active_bottom_tab == 3, "Elniron Build Console")
            .clicked()
        {
            project.active_bottom_tab = 3;
        }
        if ui
            .selectable_label(project.active_bottom_tab == 4, "Profiler")
            .clicked()
        {
            project.active_bottom_tab = 4;
        }
    });

    ui.separator();

    match project.active_bottom_tab {
        0 => draw_content_drawer(ui, project, status),
        1 => draw_log(ui, "Output Log"),
        2 => draw_log(ui, "Message Log"),
        3 => draw_log(ui, "Elniron Build Console"),
        _ => draw_log(ui, "Profiler"),
    }
}

fn draw_content_drawer(ui: &mut egui::Ui, project: &mut ProjectState, status: &mut String) {
    ui.horizontal(|ui| {
        ui.label("Path:");
        ui.label(project.asset_path.clone());
        ui.separator();
        ui.label("Filters: Blueprints, Materials, DataAssets, Maps");
    });

    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut project.search_assets).hint_text("Search assets..."));
        if ui.button("Import").clicked() {
            *status = "Import clicked (stub)".to_owned();
        }
        if ui.button("Add").clicked() {
            *status = "Add clicked (stub)".to_owned();
        }
    });

    egui::ScrollArea::vertical().show(ui, |ui| {
        for asset in &project.assets.assets {
            let q = project.search_assets.trim().to_lowercase();
            if !q.is_empty() && !asset.name.to_lowercase().contains(&q) {
                continue;
            }

            ui.horizontal(|ui| {
                ui.label("Asset");
                ui.label(asset.name.clone());
                ui.label(egui::RichText::new(asset.kind.clone()).weak());
            });
        }
    });
}

fn draw_log(ui: &mut egui::Ui, title: &str) {
    ui.label(egui::RichText::new(title).strong());
    ui.separator();
    ui.label("[12:40:01] Editor boot complete");
    ui.label("[12:40:03] Asset registry mounted");
    ui.label("[12:40:11] Ready");
}
