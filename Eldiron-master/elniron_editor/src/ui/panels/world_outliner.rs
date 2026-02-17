use crate::state::project::ProjectState;
use crate::state::selection::SelectionState;
use eframe::egui;

fn outliner_tags() -> [&'static str; 6] {
    ["All", "ELN_Region", "ELN_POI", "ELN_Spawn", "ELN_Quest", "ELN_NetZone"]
}

pub fn draw(
    ui: &mut egui::Ui,
    project: &mut ProjectState,
    selection: &mut SelectionState,
    status: &mut String,
) {
    ui.label(egui::RichText::new("World Outliner").strong());

    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut project.search_outliner)
                .hint_text("Search actors..."),
        );
        egui::ComboBox::from_id_source("outliner_filter")
            .selected_text(project.outliner_tag_filter.clone())
            .show_ui(ui, |ui| {
                for t in outliner_tags() {
                    if ui
                        .selectable_label(project.outliner_tag_filter == t, t)
                        .clicked()
                    {
                        project.outliner_tag_filter = t.to_owned();
                    }
                }
            });
    });

    ui.separator();
    ui.label("Persistent");

    egui::ScrollArea::vertical().show(ui, |ui| {
        for actor in &project.world.actors {
            let q = project.search_outliner.trim().to_lowercase();
            if !q.is_empty() && !actor.name.to_lowercase().contains(&q) {
                continue;
            }

            if project.outliner_tag_filter != "All"
                && !actor.tags.iter().any(|t| t == &project.outliner_tag_filter)
            {
                continue;
            }

            let selected = selection.selected_actor == Some(actor.id);
            let tags = actor.tags.join(",");
            let label = format!("{} [{}]", actor.name, tags);

            if ui.selectable_label(selected, label).clicked() {
                selection.selected_actor = Some(actor.id);
                *status = format!("Selected actor: {}", actor.name);
            }
        }
    });
}
