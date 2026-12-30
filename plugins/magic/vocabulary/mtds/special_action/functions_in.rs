use crate::terms;

pub fn functions_in(
    action: terms::SpecialAction,
    zone: impl Into<terms::ZoneName>,
) -> terms::SpecialAction {
    terms::SpecialAction {
        functions_in: Some(zone.into()),
        ..action
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::THIS;
    use crate::card_text;
    use crate::cost;
    use crate::terms;

    use super::functions_in;

    #[test]
    fn test_usage() {
        let action = functions_in(
            terms::SpecialAction {
                cost: cost![2].into(),
                effect: card_text::exile(THIS).into(),
                functions_in: None,
                only_if: None,
            },
            HAND,
        );
        assert_eq!(action.functions_in, Some(terms::ZoneName::Hand));
    }
}
