use atomic_delegate_macros::atomic_delegate;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::rules;
use crate::rules::traits::event::Event;

pub const CREATURE: rules::RestrictionId = rules::RestrictionId::rule("508.1a/creature");
pub const CONTROLS: rules::RestrictionId = rules::RestrictionId::rule("508.1a/controls");
pub const UNTAPPED: rules::RestrictionId = rules::RestrictionId::rule("508.1a/untapped");
pub const SUMMONING_SICK: rules::RestrictionId =
    rules::RestrictionId::rule("508.1a/controlled-since-turn-began");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Attack {
    #[arg]
    pub attacker: Entity,
}

impl Event for Attack {
    const ID: rules::EventId = rules::EventId("508.1a/attack");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::ATTACKER);

    #[atomic_delegate(Attack, Event)]
    fn restrictions() -> Vec<rules::Restriction> {}
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::rules;
    use crate::rules::traits::event::Event;
    use bevy::prelude::Entity;

    use crate::rules::traits::event_args::EventArgs;

    use super::Attack;
    use super::CONTROLS;
    use super::CREATURE;
    use super::SUMMONING_SICK;
    use super::UNTAPPED;

    #[test]
    fn test_usage() {
        assert_eq!(Attack::ID, rules::EventId("508.1a/attack"));
        assert_eq!(Attack::HOLDER, rules::ArgRef::Arg(Attack::ATTACKER));
        let restrictions = Attack::restrictions();
        assert_eq!(restrictions.len(), 4);
        assert_eq!(restrictions[0].id, CREATURE);
        assert_eq!(
            restrictions[0].condition,
            rules::has::<terms::Creature>().of(Attack::ATTACKER)
        );
        assert_eq!(restrictions[1].id, CONTROLS);
        assert_eq!(
            restrictions[1].condition,
            rules::has::<terms::OnBattlefield>().of(Attack::ATTACKER)
        );
        assert_eq!(restrictions[2].id, UNTAPPED);
        assert_eq!(
            restrictions[2].condition,
            (!rules::has::<terms::Tapped>()).of(Attack::ATTACKER)
        );
        assert_eq!(restrictions[3].id, SUMMONING_SICK);
        assert_eq!(
            restrictions[3].condition,
            (!rules::has::<terms::SummoningSick>()).of(Attack::ATTACKER)
        );
        assert_eq!(Attack::args(), &[Attack::ATTACKER,]);
        let event = Attack {
            attacker: Entity::PLACEHOLDER,
        };
        assert_eq!(
            event.arg(Attack::ATTACKER),
            Some(rules::ArgValue::Entity(Entity::PLACEHOLDER))
        );
    }
}
