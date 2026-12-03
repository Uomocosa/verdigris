use crate::logic;
use crate::terms;

pub fn counts_as(all: &terms::All, definition: impl Into<logic::Definition>) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: definition.into().widened(logic::Condition::True),
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACKS_ALONE;
    use crate::YOU;
    use crate::card_text;
    use crate::logic;

    use super::counts_as;

    #[test]
    fn test_usage() {
        let attacking_creatures_you_control =
            card_text::creature() & card_text::controlled_by(YOU) & card_text::attacking();
        let ability = counts_as(
            &card_text::all(attacking_creatures_you_control.clone()),
            ATTACKS_ALONE,
        );
        assert_eq!(ability.filter, attacking_creatures_you_control);
        assert_eq!(
            ability.modification,
            ATTACKS_ALONE.widened(logic::Condition::True)
        );
    }
}
