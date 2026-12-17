use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the damage source is not a blocking creature (CR 510.1c).
pub const NOT_A_BLOCKER: logic::RestrictionId = logic::RestrictionId::rule("510.1c/not-a-blocker");

/// The CR 510.1c combat damage assignment game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AssignCombatDamage {
    #[arg]
    pub target: Entity,
    #[arg]
    pub source: Entity,
    #[arg]
    pub amount: u32,
}

impl Event for AssignCombatDamage {
    const ID: terms::EventId = terms::EventId("510.1c/assign-combat-damage");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::SOURCE);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::AssignCombatDamage;

    #[test]
    fn assign_combat_damage_args_are_bound() {
        let target = Entity::from_raw_u32(1).unwrap();
        let source = Entity::PLACEHOLDER;
        let event = AssignCombatDamage {
            target,
            source,
            amount: 3,
        };
        assert_eq!(
            event.arg(AssignCombatDamage::TARGET),
            Some(logic::ArgValue::Entity(target))
        );
        assert_eq!(
            event.arg(AssignCombatDamage::SOURCE),
            Some(logic::ArgValue::Entity(source))
        );
        assert_eq!(
            AssignCombatDamage::ID,
            terms::EventId("510.1c/assign-combat-damage")
        );
        assert_eq!(
            AssignCombatDamage::HOLDER,
            terms::ArgRef::Arg(AssignCombatDamage::SOURCE)
        );
        assert_eq!(
            AssignCombatDamage::args(),
            &[
                AssignCombatDamage::TARGET,
                AssignCombatDamage::SOURCE,
                AssignCombatDamage::AMOUNT,
            ]
        );
    }
}
