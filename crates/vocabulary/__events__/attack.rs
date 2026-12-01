use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::players;
use crate::rules;
use crate::rules::traits::event::Event;

pub const NOT_A_CREATURE: rules::RestrictionId =
    rules::RestrictionId::rule("508.1a/not-a-creature");
pub const NOT_CONTROLLED: rules::RestrictionId =
    rules::RestrictionId::rule("508.1a/not-controlled");
pub const TAPPED: rules::RestrictionId = rules::RestrictionId::rule("508.1a/tapped");
pub const SUMMONING_SICK: rules::RestrictionId =
    rules::RestrictionId::rule("508.1a/controlled-since-turn-began");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Attack {
    #[arg]
    pub attacker: Entity,
    #[arg]
    pub player: players::PlayerId,
}

impl Event for Attack {
    const ID: rules::EventId = rules::EventId("508.1a/attack");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::ATTACKER);
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::rules;
    use crate::rules::traits::event::Event;
    use crate::rules::traits::event_args::EventArgs;

    use super::Attack;

    #[test]
    fn test_usage() {
        use crate::players;

        assert_eq!(Attack::ID, rules::EventId("508.1a/attack"));
        assert_eq!(Attack::HOLDER, rules::ArgRef::Arg(Attack::ATTACKER));
        assert_eq!(Attack::args(), &[Attack::ATTACKER, Attack::PLAYER,]);
        let event = Attack {
            attacker: Entity::PLACEHOLDER,
            player: players::PlayerId(Entity::PLACEHOLDER),
        };
        assert_eq!(
            event.arg(Attack::ATTACKER),
            Some(rules::ArgValue::Entity(Entity::PLACEHOLDER))
        );
    }
}
