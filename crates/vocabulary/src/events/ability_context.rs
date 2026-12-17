use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The spell or ability whose context is being announced (CR 603.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AbilityContext {
    #[arg]
    pub spell_or_ability: Entity,
}

#[rustfmt::skip]
impl Event for AbilityContext {
    const ID: terms::EventId = terms::EventId("603.4/ability-context");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::SPELL_OR_ABILITY);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::AbilityContext;

    #[test]
    fn ability_context_args_are_bound() {
        let ability = Entity::PLACEHOLDER;
        let event = AbilityContext {
            spell_or_ability: ability,
        };
        assert_eq!(
            event.arg(AbilityContext::SPELL_OR_ABILITY),
            Some(logic::ArgValue::Entity(ability))
        );
        assert_eq!(AbilityContext::ID, terms::EventId("603.4/ability-context"));
        assert_eq!(
            AbilityContext::HOLDER,
            terms::ArgRef::Arg(AbilityContext::SPELL_OR_ABILITY)
        );
        assert_eq!(AbilityContext::args(), &[AbilityContext::SPELL_OR_ABILITY]);
    }
}
