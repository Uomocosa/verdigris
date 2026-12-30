use crate::logic;
use crate::terms;

pub fn only_if(
    action: terms::SpecialAction,
    condition: impl Into<logic::Condition>,
) -> terms::SpecialAction {
    terms::SpecialAction {
        only_if: Some(condition.into()),
        ..action
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::only_if;

    #[test]
    fn test_usage() {
        let action = only_if(
            terms::SpecialAction {
                cost: cost![2].into(),
                effect: card_text::exile(THIS).into(),
                functions_in: None,
                only_if: None,
            },
            logic::Condition::True,
        );
        assert_eq!(action.only_if, Some(logic::Condition::True));
    }
}
