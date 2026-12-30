use bevy::prelude::Entity;

use crate::stack;

pub fn count_may_as_declined(state: &mut stack::ResolutionMayState, spell: Entity) -> bool {
    if state.pending != Some(spell) || state.decision.is_some() {
        return false;
    }
    state.pending = None;
    state.chooser = None;
    state.decision = Some(false);
    true
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::stack;

    use super::count_may_as_declined;

    #[test]
    fn test_usage() {
        let spell = Entity::from_raw_u32(3).unwrap();
        let mut state = stack::ResolutionMayState {
            pending: Some(spell),
            chooser: Some(players::PlayerId(Entity::PLACEHOLDER)),
            ..Default::default()
        };
        assert!(!count_may_as_declined(&mut state, Entity::PLACEHOLDER));
        assert!(count_may_as_declined(&mut state, spell));
        assert_eq!(state.decision, Some(false));
        assert_eq!(state.chooser, None);
        assert!(!count_may_as_declined(&mut state, spell));
    }
}
