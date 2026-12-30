use bevy::prelude::Entity;

use crate::stack;

pub fn drop_hold_for(state: &mut stack::ResolutionMayState, spell: Entity) {
    if state.pending == Some(spell) {
        state.pending = None;
        state.chooser = None;
        state.decision = None;
        state.pending_effect = None;
        state.agreed = false;
    }
    if state.choose_pending == Some(spell) {
        state.choose_pending = None;
        state.choose_rest = None;
        state.choose_outstanding = 0;
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::stack;

    use super::drop_hold_for;

    #[test]
    fn test_usage() {
        let spell = Entity::from_raw_u32(3).unwrap();
        let other = Entity::from_raw_u32(4).unwrap();
        let mut state = stack::ResolutionMayState {
            pending: Some(spell),
            chooser: Some(players::PlayerId(Entity::PLACEHOLDER)),
            decision: Some(true),
            agreed: true,
            choose_pending: Some(spell),
            choose_outstanding: 2,
            ..Default::default()
        };
        drop_hold_for(&mut state, other);
        assert_eq!(state.pending, Some(spell));
        drop_hold_for(&mut state, spell);
        assert_eq!(state.pending, None);
        assert_eq!(state.chooser, None);
        assert_eq!(state.decision, None);
        assert!(!state.agreed);
        assert_eq!(state.choose_pending, None);
        assert_eq!(state.choose_outstanding, 0);
    }
}
