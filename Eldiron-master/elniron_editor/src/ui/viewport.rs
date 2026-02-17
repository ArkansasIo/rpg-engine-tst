use crate::state::project::ProjectState;
use crate::state::selection::SelectionState;
use eframe::egui;

pub fn draw(
    ui: &mut egui::Ui,
    project: &mut ProjectState,
    selection: &mut SelectionState,
    status: &mut String,
) {
    ui.horizontal_wrapped(|ui| {
        egui::ComboBox::from_id_source("camera_mode")
            .selected_text("Perspective")
            .show_ui(ui, |ui| {
                for m in ["Perspective", "Orthographic", "Iso"] {
                    let _ = ui.selectable_label(false, m);
                }
            });

        egui::ComboBox::from_id_source("view_mode")
            .selected_text("Lit")
            .show_ui(ui, |ui| {
                for m in ["Lit", "Unlit", "Wireframe", "Collision", "Navmesh", "LOD"] {
                    let _ = ui.selectable_label(false, m);
                }
            });

        egui::ComboBox::from_id_source("show_mode")
            .selected_text("Show")
            .show_ui(ui, |ui| {
                for m in ["Actors", "FX", "Gizmos", "Grid", "Streaming Cells"] {
                    let _ = ui.selectable_label(false, m);
                }
            });

        ui.separator();
        ui.label("Scalability: Epic");
        ui.label("FPS: 60");
        ui.label("Resolution: 2560x1440");
    });

    ui.separator();

    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut project.overlay.region_grid, "Region Grid Overlay");
        ui.checkbox(&mut project.overlay.biome_heatmap, "Biome Heatmaps");
        ui.checkbox(&mut project.overlay.spawn_density, "Spawn Density Preview");
        ui.checkbox(&mut project.overlay.quest_volumes, "Quest Trigger Volumes");
        ui.checkbox(&mut project.overlay.net_interest_zones, "Network Interest Zones");
    });

    ui.add_space(6.0);

    let available = ui.available_rect_before_wrap();
    let (rect, response) = ui.allocate_exact_size(available.size(), egui::Sense::click());

    ui.painter()
        .rect_filled(rect, 0.0, egui::Color32::from_rgb(11, 11, 14));

    let grid_step = 32.0;
    let stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(24, 24, 30));

    let mut x = rect.left();
    while x < rect.right() {
        ui.painter()
            .line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], stroke);
        x += grid_step;
    }

    let mut y = rect.top();
    while y < rect.bottom() {
        ui.painter()
            .line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], stroke);
        y += grid_step;
    }

    let mut overlays = Vec::new();
    if project.overlay.region_grid {
        overlays.push("Region Grid");
    }
    if project.overlay.biome_heatmap {
        overlays.push("Biome Heatmap");
    }
    if project.overlay.spawn_density {
        overlays.push("Spawn Density");
    }
    if project.overlay.quest_volumes {
        overlays.push("Quest Volumes");
    }
    if project.overlay.net_interest_zones {
        overlays.push("Net Interest");
    }

    ui.painter().text(
        rect.left_top() + egui::vec2(10.0, 10.0),
        egui::Align2::LEFT_TOP,
        format!("Overlays: {}", overlays.join(", ")),
        egui::FontId::proportional(14.0),
        egui::Color32::from_rgb(160, 200, 240),
    );

    ui.painter().text(
        rect.center_top() + egui::vec2(0.0, 10.0),
        egui::Align2::CENTER_TOP,
        format!("{} ({})", project.map_name, project.world.actors.len()),
        egui::FontId::proportional(18.0),
        egui::Color32::from_rgb(210, 210, 220),
    );

    if let Some(id) = selection.selected_actor {
        if let Some(actor) = project.world.actors.iter().find(|a| a.id == id) {
            ui.painter().text(
                rect.left_bottom() + egui::vec2(10.0, -10.0),
                egui::Align2::LEFT_BOTTOM,
                format!("Selected: {}", actor.name),
                egui::FontId::proportional(14.0),
                egui::Color32::from_rgb(170, 220, 255),
            );
        }
    }

    if response.clicked() {
        selection.cycle_selection(&project.world);
        *status = "Viewport click: cycled selection".to_owned();
    }
}
