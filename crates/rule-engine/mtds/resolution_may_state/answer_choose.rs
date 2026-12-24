use bevy::prelude::Entity;

use crate::stack;

pub fn answer_choose(state: &mut stack::ResolutionMayState, spell: Entity) -> bool {
    if state.choose_pending != Some(spell) || state.choose_outstanding == 0 {
        return false;
    }
    state.choose_outstanding = state.choose_outstanding.saturating_sub(1);
    state.choose_outstanding == 0
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::stack;

    use super::answer_choose;

    #[test]
    fn test_usage() {
        let spell = Entity::from_raw_u32(3).unwrap();
        let mut state = stack::ResolutionMayState {
            choose_pending: Some(spell),
            choose_outstanding: 2,
            ..Default::default()
        };
        assert!(!answer_choose(&mut state, spell));
        assert_eq!(state.choose_outstanding, 1);
        assert!(answer_choose(&mut state, spell));
        assert!(!answer_choose(&mut state, spell));
    }
}
