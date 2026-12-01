use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct BecomeTarget {
    #[arg]
    pub target: Entity,
    #[arg]
    pub spell_or_ability: Entity,
}

impl Event for BecomeTarget {
    const ID: terms::EventId = terms::EventId("601.2c/become-target");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::TARGET);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::BecomeTarget;

    #[test]
    fn test_usage() {
        let target = Entity::PLACEHOLDER;
        let spell = Entity::from_raw_u32(1).unwrap();
        let event = BecomeTarget {
            target,
            spell_or_ability: spell,
        };
        assert_eq!(
            event.arg(BecomeTarget::TARGET),
            Some(logic::ArgValue::Entity(target))
        );
        assert_eq!(
            event.arg(BecomeTarget::SPELL_OR_ABILITY),
            Some(logic::ArgValue::Entity(spell))
        );
        assert_eq!(BecomeTarget::ID, terms::EventId("601.2c/become-target"));
        assert_eq!(
            BecomeTarget::HOLDER,
            terms::ArgRef::Arg(BecomeTarget::TARGET)
        );
        assert_eq!(BecomeTarget::restrictions(), Vec::new());
        assert_eq!(
            BecomeTarget::args(),
            &[BecomeTarget::TARGET, BecomeTarget::SPELL_OR_ABILITY,]
        );
    }
}
