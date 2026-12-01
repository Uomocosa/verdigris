use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct DeclareAttackers {
    #[arg]
    pub attackers: Vec<Entity>,
}

impl Event for DeclareAttackers {
    const ID: terms::EventId = terms::EventId("508.1a/declare-attackers");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::ATTACKERS);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use crate::events;

    use super::DeclareAttackers;

    #[test]
    fn test_usage() {
        assert_eq!(
            DeclareAttackers::ID,
            terms::EventId("508.1a/declare-attackers")
        );
        assert_eq!(
            DeclareAttackers::HOLDER,
            terms::ArgRef::Arg(DeclareAttackers::ATTACKERS)
        );
        assert_eq!(
            DeclareAttackers::restrictions(),
            Vec::<terms::Restriction>::new()
        );
        assert_eq!(DeclareAttackers::args(), &[DeclareAttackers::ATTACKERS,]);
        let attackers = vec![Entity::PLACEHOLDER];
        let event = DeclareAttackers {
            attackers: attackers.clone(),
        };
        assert_eq!(
            event.arg(DeclareAttackers::ATTACKERS),
            Some(logic::ArgValue::Entities(attackers))
        );
        assert_eq!(
            events::Attack::restrictions().len(),
            4,
            "per-creature legality lives on Attack",
        );
    }
}
