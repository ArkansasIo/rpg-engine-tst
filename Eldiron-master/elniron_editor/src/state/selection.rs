use crate::state::project::WorldState;
use uuid::Uuid;

#[derive(Default)]
pub struct SelectionState {
    pub selected_actor: Option<Uuid>,
    index: usize,
}

impl SelectionState {
    pub fn cycle_selection(&mut self, world: &WorldState) {
        if world.actors.is_empty() {
            self.selected_actor = None;
            self.index = 0;
            return;
        }

        self.index = (self.index + 1) % world.actors.len();
        self.selected_actor = Some(world.actors[self.index].id);
    }
}
