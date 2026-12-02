use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

pub const NOT_A_CREATURE: logic::RestrictionId =
    logic::RestrictionId::rule("508.1a/not-a-creature");
pub const NOT_CONTROLLED: logic::RestrictionId =
    logic::RestrictionId::rule("508.1a/not-controlled");
pub const TAPPED: logic::RestrictionId = logic::RestrictionId::rule("508.1a/tapped");
pub const SUMMONING_SICK: logic::RestrictionId =
    logic::RestrictionId::rule("508.1a/controlled-since-turn-began");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Attack {
    #[arg]
    pub attacker: Entity,
    #[arg]
    pub player: terms::PlayerId,
}

impl Event for Attack {
    const ID: terms::EventId = terms::EventId("508.1a/attack");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::ATTACKER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;

    use super::Attack;

    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        use crate::terms;

        assert_eq!(Attack::ID, terms::EventId("508.1a/attack"));
        assert_eq!(Attack::HOLDER, terms::ArgRef::Arg(Attack::ATTACKER));
        assert_eq!(Attack::args(), &[Attack::ATTACKER, Attack::PLAYER,]);
        let event = Attack {
            attacker: Entity::PLACEHOLDER,
            player: terms::PlayerId(Entity::PLACEHOLDER),
        };
        assert_eq!(
            event.arg(Attack::ATTACKER),
            Some(logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
    }
}
