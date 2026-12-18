use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 702.85 cascade action.
///
/// An `Attempt` announces the cascade; the `Did` says it happened (the exiled cards were cast
/// or put on the bottom). `source` is the spell with cascade, whose mana value bounds the
/// search.
///
/// 702.85a Cascade is a triggered ability that functions only while the spell with cascade is
/// on the stack. “Cascade” means “When you cast this spell, exile cards from the top of your
/// library until you exile a nonland card whose mana value is less than this spell’s mana
/// value. You may cast that card without paying its mana cost if the resulting spell’s mana
/// value is less than this spell’s mana value. Then put all cards exiled this way that weren’t
/// cast on the bottom of your library in a random order.”
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct Cascade {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    #[arg]
    pub source: Entity,
}

impl Event for Cascade {
    const ID: terms::EventId = terms::EventId("702.85/cascade");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Cascade;

    #[test]
    fn cascade_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Cascade {
            player,
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
        };
        assert_eq!(
            event.arg(Cascade::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Cascade::CAUSE),
            Some(crate::logic::ArgValue::Event(terms::EventId(
                "608.2/resolve"
            )))
        );
        assert_eq!(
            event.arg(Cascade::SOURCE),
            Some(crate::logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
        assert_eq!(Cascade::ID, terms::EventId("702.85/cascade"));
        assert_eq!(Cascade::HOLDER, terms::ArgRef::Arg(Cascade::PLAYER));
    }
}
