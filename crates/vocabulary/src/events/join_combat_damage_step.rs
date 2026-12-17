use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 510.4 event of a creature joining the combat damage step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct JoinCombatDamageStep {
    #[arg]
    pub creature: Entity,
}

impl Event for JoinCombatDamageStep {
    const ID: terms::EventId = terms::EventId("510.4/join-combat-damage-step");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CREATURE);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::JoinCombatDamageStep;

    #[test]
    fn join_combat_damage_step_args_are_bound() {
        let creature = Entity::PLACEHOLDER;
        let event = JoinCombatDamageStep { creature };
        assert_eq!(
            event.arg(JoinCombatDamageStep::CREATURE),
            Some(logic::ArgValue::Entity(creature))
        );
        assert_eq!(
            JoinCombatDamageStep::ID,
            terms::EventId("510.4/join-combat-damage-step")
        );
        assert_eq!(
            JoinCombatDamageStep::HOLDER,
            terms::ArgRef::Arg(JoinCombatDamageStep::CREATURE)
        );
        assert_eq!(
            JoinCombatDamageStep::args(),
            &[JoinCombatDamageStep::CREATURE,]
        );
    }
}
