use crate::prelude::*;

/// The 601.2c moment an object becomes the target of a spell or ability.
///
/// The chosen objects and/or players each become a target of that spell. Abilities that trigger on
/// that become the target wait to be put on the stack until the spell has finished being cast.
/// (CR 601.2c)
pub const BECOME_TARGET: logic::Definition<events::BecomeTarget> =
    logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("601.2c/become-target");

const fn default() -> logic::Definition {
    logic::Definition::event_by::<events::BecomeTarget>(events::BecomeTarget::TARGET)
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use super::BECOME_TARGET;
    use super::default;

    #[test]
    fn test_usage() {
        assert_eq!(
            BECOME_TARGET.named(),
            Some(logic::DefinitionRef {
                id: terms::DefinitionId("601.2c/become-target"),
                meaning: Box::new(logic::Condition::from(default())),
            })
        );
        assert_eq!(
            default().condition(),
            logic::Condition::EventIs(
                events::BecomeTarget::ID,
                terms::ArgRef::Arg(events::BecomeTarget::TARGET)
            )
        );
    }
}
