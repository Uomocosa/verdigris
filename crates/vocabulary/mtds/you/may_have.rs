use crate::logic;
use crate::terms;

pub const fn may_have(_: logic::You, replacement: terms::Replacement) -> terms::OptionalEntering {
    terms::OptionalEntering {
        replacement,
        otherwise: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::YOU;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::may_have;

    #[test]
    fn test_usage() {
        let replacement = card_text::enters_with(1 * PLUS_ONE_PLUS_ONE);
        let optional = may_have(logic::You, replacement.clone());
        assert_eq!(optional.replacement, replacement);
        assert_eq!(optional.otherwise, None);
        assert_eq!(YOU.may_have(replacement), optional);

        let with_otherwise =
            YOU.may_have(card_text::enters_with(1 * PLUS_ONE_PLUS_ONE)).otherwise(|entered| {
                card_text::gain(card_text::haste()).object_from(entered).until_end_of_game()
            });
        let terms::Replacement::Rule(change) = terms::Replacement::from(with_otherwise);
        let terms::Change::Modify { modification, .. } = &change.change else {
            panic!("enters_with builds Modify");
        };
        let terms::EnteringModification::Optional {
            modification,
            otherwise,
        } = modification
        else {
            panic!("may_have marks the entering modification optional");
        };
        assert_eq!(
            **modification,
            terms::EnteringModification::EntersWithCounters(1 * PLUS_ONE_PLUS_ONE)
        );
        assert!(otherwise.is_some());
    }
}
