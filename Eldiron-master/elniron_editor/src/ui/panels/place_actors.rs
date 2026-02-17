use crate::state::project::ProjectState;
use eframe::egui;

pub fn draw(ui: &mut egui::Ui, project: &mut ProjectState, status: &mut String) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Place Actors").strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::TextEdit::singleline(&mut project.search_place_actors)
                    .hint_text("Search actors..."),
            );
        });
    });

    ui.separator();

    ui.collapsing("Tools", |ui| {
        for t in [
            "Terrain Sculpt",
            "Foliage Paint",
            "Tile/Map Paint",
            "Entity Placer",
            "Nav/AI Bake",
        ] {
            if ui.button(t).clicked() {
                *status = format!("Tool selected: {t}");
            }
        }
    });

    egui::ScrollArea::vertical().show(ui, |ui| {
        for category in &project.place_actor_categories {
            ui.collapsing(category.name.clone(), |ui| {
                for item in &category.items {
                    let query = project.search_place_actors.trim().to_lowercase();
                    if !query.is_empty() && !item.to_lowercase().contains(&query) {
                        continue;
                    }

                    if ui.button(item).clicked() {
                        *status = format!("Place actor: {item}");
                    }
                }
            });
        }
    });
}
