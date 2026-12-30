use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

pub use crate::events::sacrifice_request::SacrificeRequest;

/// Choice id for choosing a permanent to sacrifice (CR 701.21a).
pub const CHOOSE_SACRIFICES: terms::ChoiceId = terms::ChoiceId("701.21a/sacrifice");
/// Restriction: the chosen object is not a permanent (CR 701.21a).
pub const NOT_A_PERMANENT: logic::RestrictionId = logic::RestrictionId::rule("701.21a/permanent");

/// The CR 701.21a sacrifice game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Sacrifice {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
    #[arg]
    pub player: terms::PlayerId,
    /// The source of the ability whose resolution performs the sacrifice (702.110b). (CR 113.7)
    #[arg]
    pub source: Entity,
}

impl Event for Sacrifice {
    const ID: terms::EventId = terms::EventId("701.21a/sacrifice");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Sacrifice;

    #[test]
    fn sacrifice_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let source = Entity::from_raw_u32(1).unwrap();
        let event = Sacrifice {
            permanent,
            cause: terms::EventId("608.2/resolve"),
            player: terms::PlayerId(Entity::PLACEHOLDER),
            source,
        };
        assert_eq!(
            event.arg(Sacrifice::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Sacrifice::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(
            event.arg(Sacrifice::SOURCE),
            Some(logic::ArgValue::Entity(source))
        );
        assert_eq!(Sacrifice::ID, terms::EventId("701.21a/sacrifice"));
        assert_eq!(Sacrifice::HOLDER, terms::ArgRef::Arg(Sacrifice::PERMANENT));
        assert_eq!(
            Sacrifice::args(),
            &[
                Sacrifice::PERMANENT,
                Sacrifice::CAUSE,
                Sacrifice::PLAYER,
                Sacrifice::SOURCE,
            ]
        );
    }
}
