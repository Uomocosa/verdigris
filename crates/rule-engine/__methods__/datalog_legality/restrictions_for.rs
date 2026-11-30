use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality_rules;
use crate::rules;

pub fn restrictions_for<E: Event>() -> Vec<rules::Restriction> {
    if E::ID == events::Attack::ID {
        return legality_rules::r508_1a_declare_attackers::r508_1a_declare_attackers();
    }
    E::restrictions()
}

#[cfg(test)]
mod tests {
    use vocabulary::rules::traits::event::Event;

    use crate::events;

    use super::restrictions_for;

    #[test]
    fn test_usage() {
        let attack = restrictions_for::<events::Attack>();
        assert_eq!(attack.len(), 4);
        assert_eq!(attack[0].id, events::attack::CREATURE);
        assert_eq!(attack[1].id, events::attack::CONTROLS);
        assert_eq!(attack[2].id, events::attack::UNTAPPED);
        assert_eq!(attack[3].id, events::attack::SUMMONING_SICK);
        assert_eq!(
            restrictions_for::<events::Play>(),
            events::Play::restrictions(),
            "events without a migrated rule fall back to the vocabulary body"
        );
    }
}
