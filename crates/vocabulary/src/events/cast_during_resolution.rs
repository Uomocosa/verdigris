use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// 608.2g: a player casts a spell while another spell or ability is resolving, following the
/// steps in rules 601.2a–i except no player receives priority after it is cast.
///
/// `from` is the zone the card is in when this cast is announced, and `payment` says how
/// it is paid for (118.9: “You may cast [this object] without paying its mana cost”):
/// `WithoutPayingManaCost`, or `Instead` with the alternative cost to pay (118.9a).
/// `cast` is written only on the `Did`: whether the card was
/// cast. A cast that is returned before it completes (732.1) is reported with `cast: false`,
/// so the rest of the effect can tell “cast” from “not cast”; the `Attempt` carries
/// `cast: false` because nothing has been cast yet. `card` is the exact object to cast
/// (603.7c: if it is no longer in the zone it is expected to be in, the effect does not
/// affect it); `source` is the ability whose resolution offers the cast.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct CastDuringResolution {
    #[arg]
    pub card: Entity,
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    #[arg]
    pub source: Entity,
    pub from: terms::ZoneName,
    pub payment: terms::Payment,
    pub cast: bool,
    /// 608.2d: the player already said yes to this cast (an enclosing “may”), so the cast is not
    /// asked again.
    pub agreed: bool,
}

impl Event for CastDuringResolution {
    const ID: terms::EventId = terms::EventId("608.2g/cast-during-resolution");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::CastDuringResolution;

    #[test]
    fn cast_during_resolution_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = CastDuringResolution {
            card: Entity::PLACEHOLDER,
            player,
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
            from: terms::ZoneName::Exile,
            payment: terms::Payment::WithoutPayingManaCost,
            cast: false,
            agreed: false,
        };
        assert_eq!(
            event.arg(CastDuringResolution::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(CastDuringResolution::CAUSE),
            Some(crate::logic::ArgValue::Event(terms::EventId(
                "608.2/resolve"
            )))
        );
        assert_eq!(
            event.arg(CastDuringResolution::CARD),
            Some(crate::logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
        assert_eq!(
            event.arg(CastDuringResolution::SOURCE),
            Some(crate::logic::ArgValue::Entity(Entity::PLACEHOLDER))
        );
        assert_eq!(
            CastDuringResolution::ID,
            terms::EventId("608.2g/cast-during-resolution")
        );
        assert_eq!(
            CastDuringResolution::HOLDER,
            terms::ArgRef::Arg(CastDuringResolution::PLAYER)
        );
    }
}
