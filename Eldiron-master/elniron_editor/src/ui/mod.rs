pub mod panels;
pub mod topbar;
pub mod viewport;

use crate::app::PanelId;
use crate::state::project::ProjectState;
use crate::state::selection::SelectionState;
use egui_dock::Style;

pub fn dock_style() -> Style {
    let mut style = Style::from_egui(&egui::Style::default());
    style.tab_bar.height = 28.0;
    style
}

pub struct DockViewer<'a> {
    pub project: &'a mut ProjectState,
    pub selection: &'a mut SelectionState,
    pub status_text: &'a mut String,
}

impl egui_dock::TabViewer for DockViewer<'_> {
    type Tab = PanelId;

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        match tab {
            PanelId::PlaceActors => "Place Actors".into(),
            PanelId::Viewport => "Viewport".into(),
            PanelId::WorldOutliner => "World Outliner".into(),
            PanelId::Details => "Details".into(),
            PanelId::BottomTabs => "Bottom".into(),
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab) {
        match tab {
            PanelId::PlaceActors => {
                panels::place_actors::draw(ui, self.project, self.status_text);
            }
            PanelId::Viewport => {
                crate::ui::viewport::draw(ui, self.project, self.selection, self.status_text);
            }
            PanelId::WorldOutliner => {
                panels::world_outliner::draw(ui, self.project, self.selection, self.status_text);
            }
            PanelId::Details => {
                panels::details::draw(ui, self.project, self.selection, self.status_text);
            }
            PanelId::BottomTabs => {
                panels::bottom_tabs::draw(ui, self.project, self.status_text);
            }
        }
    }
}
