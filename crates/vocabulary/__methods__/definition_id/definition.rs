use crate::logic;
use crate::terms;

pub const fn definition(
    definition_id: terms::DefinitionId,
    condition: logic::Condition,
) -> terms::Definition {
    terms::Definition {
        id: definition_id,
        condition,
        unwaivable: false,
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use super::definition;

    #[test]
    fn test_usage() {
        let id = terms::DefinitionId("glossary/lethal-damage");
        let built = definition(id, !card_text::has::<terms::Tapped>());
        assert_eq!(built.id, terms::DefinitionId("glossary/lethal-damage"));
        assert_eq!(built.condition, !card_text::has::<terms::Tapped>());
    }
}
