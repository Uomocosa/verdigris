use crate::card_text;

use crate::logic;
use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::{Entity, Message};
use verdigris_event_derive::EventArgs;

pub const SACRIFICE: terms::ChoiceId = terms::ChoiceId("701.21a/sacrifice");
pub const NOT_A_PERMANENT: logic::RestrictionId = logic::RestrictionId::rule("701.21a/permanent");

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct SacrificeRequest {
    pub player: terms::PlayerId,
    pub count: u32,
    pub cause: terms::EventId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Sacrifice {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Sacrifice {
    const ID: terms::EventId = terms::EventId("701.21a/sacrifice");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);

    fn restrictions() -> Vec<terms::Restriction> {
        vec![
            NOT_A_PERMANENT
                .restriction(card_text::has::<terms::OnBattlefield>().of(Self::PERMANENT)),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::Sacrifice;
    use crate::card_text;
    use crate::events::sacrifice::NOT_A_PERMANENT;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = Sacrifice {
            permanent,
            cause: terms::EventId("608.2/resolve"),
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
        let restrictions = Sacrifice::restrictions();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, NOT_A_PERMANENT);
        assert_eq!(
            restrictions[0].condition,
            card_text::has::<terms::OnBattlefield>().of(Sacrifice::PERMANENT)
        );
        assert_eq!(
            Sacrifice::args(),
            &[Sacrifice::PERMANENT, Sacrifice::CAUSE,]
        );
    }
}
