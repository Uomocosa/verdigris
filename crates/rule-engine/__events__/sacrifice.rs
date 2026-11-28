use bevy::prelude::{Entity, Message};
use verdigris_event_derive::EventArgs;

use crate::actions;
use crate::cards;
use crate::players;
use crate::rules;
use crate::rules::traits::event::Event;

pub const SACRIFICE: actions::ChoiceId = actions::ChoiceId("701.21a/sacrifice");
pub const NOT_A_PERMANENT: rules::RestrictionId = rules::RestrictionId::rule("701.21a/permanent");

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct SacrificeRequest {
    pub player: players::PlayerId,
    pub count: u32,
    pub cause: rules::EventId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Sacrifice {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: rules::EventId,
}

impl Event for Sacrifice {
    const ID: rules::EventId = rules::EventId("701.21a/sacrifice");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::PERMANENT);

    fn restrictions() -> Vec<rules::Restriction> {
        vec![NOT_A_PERMANENT.restriction(rules::has::<cards::OnBattlefield>().of(Self::PERMANENT))]
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::cards;
    use crate::rules;
    use crate::rules::traits::event::Event;
    use crate::rules::traits::event_args::EventArgs;

    use super::NOT_A_PERMANENT;
    use super::Sacrifice;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = Sacrifice {
            permanent,
            cause: rules::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Sacrifice::PERMANENT),
            Some(rules::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Sacrifice::CAUSE),
            Some(rules::ArgValue::Event(rules::EventId("608.2/resolve")))
        );
        assert_eq!(Sacrifice::ID, rules::EventId("701.21a/sacrifice"));
        assert_eq!(Sacrifice::HOLDER, rules::ArgRef::Arg(Sacrifice::PERMANENT));
        let restrictions = Sacrifice::restrictions();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, NOT_A_PERMANENT);
        assert_eq!(
            restrictions[0].condition,
            rules::has::<cards::OnBattlefield>().of(Sacrifice::PERMANENT)
        );
        assert_eq!(
            Sacrifice::args(),
            &[Sacrifice::PERMANENT, Sacrifice::CAUSE,]
        );
    }
}
