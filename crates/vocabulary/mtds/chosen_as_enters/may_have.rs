use crate::logic;
use crate::terms;

pub fn may_have(_: logic::ChosenAsEnters, replacement: terms::Replacement) -> terms::Replacement {
    let terms::Replacement::Rule(mut change) = replacement;
    if let terms::Change::Modify { modification, .. } = &mut change.change {
        let scaled = match &*modification {
            terms::EnteringModification::EntersWithCounters(amount) => match amount.count {
                terms::Amount::Fixed(count) => Some(
                    terms::EnteringModification::EntersWithCounters(terms::CounterAmount {
                        count: terms::Amount::Times(
                            terms::KeywordAmount(i32::try_from(count).unwrap_or(i32::MAX)),
                            Box::new(terms::Amount::ChosenAsEntersCount),
                        ),
                        kind: amount.kind,
                    }),
                ),
                _ => None,
            },
            terms::EnteringModification::WithFollowUp {
                modification,
                effect,
            } => match &**modification {
                terms::EnteringModification::EntersWithCounters(amount) => match amount.count {
                    terms::Amount::Fixed(count) => {
                        Some(terms::EnteringModification::WithFollowUp {
                            modification: Box::new(
                                terms::EnteringModification::EntersWithCounters(
                                    terms::CounterAmount {
                                        count: terms::Amount::Times(
                                            terms::KeywordAmount(
                                                i32::try_from(count).unwrap_or(i32::MAX),
                                            ),
                                            Box::new(terms::Amount::ChosenAsEntersCount),
                                        ),
                                        kind: amount.kind,
                                    },
                                ),
                            ),
                            effect: effect.clone(),
                        })
                    }
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        };
        if let Some(scaled) = scaled {
            *modification = scaled;
        }
    }
    terms::Replacement::Rule(change)
}

#[cfg(test)]
mod tests {
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::may_have;

    #[test]
    fn test_usage() {
        let chosen = logic::ChosenAsEnters;
        let follow_up = card_text::draw(1);
        assert_eq!(
            may_have(
                chosen,
                card_text::enters_with(3 * PLUS_ONE_PLUS_ONE).with_follow_up(follow_up.clone()),
            ),
            card_text::enters_with(3 * chosen.count() * PLUS_ONE_PLUS_ONE)
                .with_follow_up(follow_up),
        );
        assert_eq!(
            may_have(chosen, card_text::enters_with(3 * PLUS_ONE_PLUS_ONE)),
            card_text::enters_with(3 * chosen.count() * PLUS_ONE_PLUS_ONE),
        );
        let unchanged =
            card_text::enters_with(terms::Amount::ChosenAsEntersCount * PLUS_ONE_PLUS_ONE);
        assert_eq!(may_have(chosen, unchanged.clone()), unchanged);
    }
}
