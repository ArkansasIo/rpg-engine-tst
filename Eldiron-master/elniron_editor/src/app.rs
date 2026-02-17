use crate::state::project::ProjectState;
use crate::state::selection::SelectionState;
use crate::theme::apply_elni_dark_theme;
use crate::ui;
use eframe::egui;
use egui_dock::{DockArea, DockState, NodeIndex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelId {
    PlaceActors,
    Viewport,
    WorldOutliner,
    Details,
    BottomTabs,
}

pub struct ElnironEditorApp {
    dock_state: DockState<PanelId>,
    project: ProjectState,
    selection: SelectionState,
    status_text: String,
}

impl ElnironEditorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_elni_dark_theme(&cc.egui_ctx);

        let mut dock_state = DockState::new(vec![PanelId::Viewport]);
        let root: NodeIndex = NodeIndex::root();
        let [_, center] =
            dock_state
                .main_surface_mut()
                .split_left(root, 0.22, vec![PanelId::PlaceActors]);
        let [center, right] =
            dock_state
                .main_surface_mut()
                .split_right(center, 0.26, vec![PanelId::WorldOutliner]);

        dock_state
            .main_surface_mut()
            .split_below(right, 0.52, vec![PanelId::Details]);
        dock_state
            .main_surface_mut()
            .split_below(center, 0.30, vec![PanelId::BottomTabs]);

        let project = ProjectState::demo();
        let mut selection = SelectionState::default();
        selection.selected_actor = project.world.actors.first().map(|a| a.id);

        Self {
            dock_state,
            project,
            selection,
            status_text: "Ready".to_owned(),
        }
    }
}

impl eframe::App for ElnironEditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ui::topbar::draw_topbar(ctx, &mut self.project, &mut self.status_text);

        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(24.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Status:").strong());
                    ui.label(self.status_text.clone());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label("Scalability: Epic");
                        ui.separator();
                        ui.label("LOD: 0");
                        ui.separator();
                        ui.label("FPS: 60");
                    });
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let mut viewer = ui::DockViewer {
                project: &mut self.project,
                selection: &mut self.selection,
                status_text: &mut self.status_text,
            };

            DockArea::new(&mut self.dock_state)
                .style(ui::dock_style())
                .show_inside(ui, &mut viewer);
        });

        ctx.request_repaint();
    }
}
