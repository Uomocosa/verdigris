use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 613.4c Layer 7c: Effects and counters that modify power and/or toughness (but don’t set power
/// and/or toughness to a specific number or value) are applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct ModifyPowerToughness {
    #[arg]
    pub target: Entity,
    pub power: i32,
    pub toughness: i32,
    pub duration: terms::Duration,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for ModifyPowerToughness {
    const ID: terms::EventId = terms::EventId("613.4c/modify-power-toughness");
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

    use super::ModifyPowerToughness;

    #[test]
    fn modify_power_toughness_args_are_bound() {
        let target = Entity::PLACEHOLDER;
        let event = ModifyPowerToughness {
            target,
            power: 1,
            toughness: 2,
            duration: terms::Duration::UntilEndOfTurn,
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(
            event.arg(ModifyPowerToughness::TARGET),
            Some(logic::ArgValue::Entity(target))
        );
        assert_eq!(
            event.arg(ModifyPowerToughness::CAUSE),
            Some(logic::ArgValue::Event(RESOLUTION_CAUSE))
        );
        assert_eq!(
            ModifyPowerToughness::ID,
            terms::EventId("613.4c/modify-power-toughness")
        );
        assert_eq!(
            ModifyPowerToughness::HOLDER,
            terms::ArgRef::Arg(ModifyPowerToughness::TARGET)
        );
        assert_eq!(
            ModifyPowerToughness::args(),
            &[ModifyPowerToughness::TARGET, ModifyPowerToughness::CAUSE]
        );
    }
}
