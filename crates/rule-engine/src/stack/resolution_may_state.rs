use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::message::MessageCursor;
use bevy::prelude::{Entity, Resource};
use magic_vocabulary::logic;

use crate::players;
use crate::stack;

#[derive(Resource, Debug, Clone, Default)]
pub struct ResolutionMayState {
    pub pending: Option<Entity>,
    pub chooser: Option<players::PlayerId>,
    pub decision: Option<bool>,
    pub agreed: bool,
    pub pending_effect: Option<logic::Effect>,
    pub choose_pending: Option<Entity>,
    pub choose_rest: Option<logic::Effect>,
    pub choose_outstanding: u32,
    pub sequence_pending: bool,
    pub resolutions_read: MessageCursor<stack::Resolution>,
}

#[atomic_delegates]
impl ResolutionMayState {
    pub(crate) fn answer_choose(&mut self, spell: Entity) -> bool {}

    pub(crate) fn count_may_as_declined(&mut self, spell: Entity) -> bool {}

    pub(crate) fn drop_hold_for(&mut self, spell: Entity) {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::stack;

    #[test]
    fn test_usage() {
        let mut state = stack::ResolutionMayState::default();
        assert!(!state.answer_choose(Entity::PLACEHOLDER));
        assert!(!state.count_may_as_declined(Entity::PLACEHOLDER));
        state.drop_hold_for(Entity::PLACEHOLDER);
        assert_eq!(state.pending, None);
    }
}
