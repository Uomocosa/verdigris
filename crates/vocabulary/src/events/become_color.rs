use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 613.1e Layer 5: Color-changing effects are applied.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct BecomeColor {
    #[arg]
    pub target: Entity,
    pub colors: Vec<terms::Color>,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for BecomeColor {
    const ID: terms::EventId = terms::EventId("613.1e/become-color");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::TARGET);
}

#[cfg(test)]
mod tests {
    use crate::RESOLUTION_CAUSE;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::BecomeColor;

    #[test]
    fn become_color_args_are_bound() {
        let target = Entity::PLACEHOLDER;
        let event = BecomeColor {
            target,
            colors: vec![terms::Color::Blue],
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(
            event.arg(BecomeColor::TARGET),
            Some(logic::ArgValue::Entity(target))
        );
        assert_eq!(
            event.arg(BecomeColor::CAUSE),
            Some(logic::ArgValue::Event(RESOLUTION_CAUSE))
        );
        assert_eq!(BecomeColor::ID, terms::EventId("613.1e/become-color"));
        assert_eq!(BecomeColor::HOLDER, terms::ArgRef::Arg(BecomeColor::TARGET));
        assert_eq!(
            BecomeColor::args(),
            &[BecomeColor::TARGET, BecomeColor::CAUSE]
        );
    }
}
