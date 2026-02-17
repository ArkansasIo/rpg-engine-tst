use crate::state::project::ProjectState;
use crate::state::selection::SelectionState;
use eframe::egui;

pub fn draw(
    ui: &mut egui::Ui,
    project: &mut ProjectState,
    selection: &mut SelectionState,
    status: &mut String,
) {
    ui.label(egui::RichText::new("Details").strong());
    ui.separator();

    let Some(id) = selection.selected_actor else {
        ui.label(egui::RichText::new("No actor selected").weak());
        return;
    };

    let Some(actor) = project.world.actors.iter_mut().find(|a| a.id == id) else {
        ui.label(egui::RichText::new("Invalid selection").weak());
        return;
    };

    egui::Grid::new("details_grid")
        .num_columns(2)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            ui.label("Name");
            if ui.text_edit_singleline(&mut actor.name).changed() {
                *status = "Actor renamed".to_owned();
            }
            ui.end_row();

            ui.label("Type");
            ui.label(actor.kind.clone());
            ui.end_row();

            ui.label("Transform");
            ui.horizontal(|ui| {
                ui.label("X");
                ui.add(egui::DragValue::new(&mut actor.transform.x));
                ui.label("Y");
                ui.add(egui::DragValue::new(&mut actor.transform.y));
                ui.label("Z");
                ui.add(egui::DragValue::new(&mut actor.transform.z));
            });
            ui.end_row();

            ui.label("Enabled");
            ui.checkbox(&mut actor.enabled, "");
            ui.end_row();
        });

    ui.add_space(8.0);

    ui.collapsing("Region Settings", |ui| {
        ui.label("seed: 1209321");
        ui.label("cell_size: 128");
        ui.label("streaming: enabled");
    });

    ui.collapsing("Spawn Rules", |ui| {
        ui.label("table: mobs/forest");
        ui.label("rarity_curve: forest_default");
        ui.label("time_of_day: dusk-night");
    });

    ui.collapsing("Quest Hooks", |ui| {
        ui.label("event: OnPlayerEnter");
        ui.label("condition: QuestA >= Stage2");
        ui.label("output: ActivateNode(Dialogue_07)");
    });

    ui.collapsing("Replication", |ui| {
        ui.label("interest_radius: 60m");
        ui.label("net_cull: low");
        ui.label("authority: server");
    });
}
