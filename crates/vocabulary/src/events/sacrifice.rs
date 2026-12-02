use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

pub use crate::events::sacrifice_request::SacrificeRequest;

pub const SACRIFICE: terms::ChoiceId = terms::ChoiceId("701.21a/sacrifice");
pub const NOT_A_PERMANENT: logic::RestrictionId = logic::RestrictionId::rule("701.21a/permanent");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Sacrifice {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
    #[arg]
    pub player: terms::PlayerId,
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

    use super::Sacrifice;

    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = Sacrifice {
            permanent,
            cause: terms::EventId("608.2/resolve"),
            player: terms::PlayerId(Entity::PLACEHOLDER),
        };
        assert_eq!(
            event.arg(Sacrifice::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Sacrifice::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Sacrifice::ID, terms::EventId("701.21a/sacrifice"));
        assert_eq!(Sacrifice::HOLDER, terms::ArgRef::Arg(Sacrifice::PERMANENT));
        assert_eq!(
            Sacrifice::args(),
            &[Sacrifice::PERMANENT, Sacrifice::CAUSE, Sacrifice::PLAYER,]
        );
    }
}
