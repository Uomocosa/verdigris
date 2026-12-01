use crate::logic;
use crate::logic::event::Event;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

pub const CREATURE: logic::RestrictionId = logic::RestrictionId::rule("508.1a/creature");
pub const CONTROLS: logic::RestrictionId = logic::RestrictionId::rule("508.1a/controls");
pub const UNTAPPED: logic::RestrictionId = logic::RestrictionId::rule("508.1a/untapped");
pub const SUMMONING_SICK: logic::RestrictionId =
    logic::RestrictionId::rule("508.1a/controlled-since-turn-began");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Attack {
    #[arg]
    pub attacker: Entity,
}

impl Event for Attack {
    const ID: terms::EventId = terms::EventId("508.1a/attack");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::ATTACKER);

    #[atomic_delegate(Attack, Event)]
    fn restrictions() -> Vec<terms::Restriction> {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Attack;
    use super::CONTROLS;
    use super::CREATURE;
    use super::SUMMONING_SICK;
    use super::UNTAPPED;

    #[test]
    fn test_usage() {
        assert_eq!(Attack::ID, terms::EventId("508.1a/attack"));
        assert_eq!(Attack::HOLDER, terms::ArgRef::Arg(Attack::ATTACKER));
        let restrictions = Attack::restrictions();
        assert_eq!(restrictions.len(), 4);
        assert_eq!(restrictions[0].id, CREATURE);
        assert_eq!(
            restrictions[0].condition,
            card_text::has::<terms::Creature>().of(Attack::ATTACKER)
        );
        assert_eq!(restrictions[1].id, CONTROLS);
        assert_eq!(
            restrictions[1].condition,
            card_text::has::<terms::OnBattlefield>().of(Attack::ATTACKER)
        );
        assert_eq!(restrictions[2].id, UNTAPPED);
        assert_eq!(
            restrictions[2].condition,
            (!card_text::has::<terms::Tapped>()).of(Attack::ATTACKER)
        );
        assert_eq!(restrictions[3].id, SUMMONING_SICK);
        assert_eq!(
            restrictions[3].condition,
            (!card_text::has::<terms::SummoningSick>()).of(Attack::ATTACKER)
        );
        assert_eq!(Attack::args(), &[Attack::ATTACKER,]);
        let event = Attack {
            attacker: Entity::PLACEHOLDER,
        };
        assert_eq!(
            event.arg(Attack::ATTACKER),
            Some(logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
    }
}
