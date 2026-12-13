use crate::events;
use crate::logic;
use crate::terms;

pub fn costs_less_to_cast_for_each(
    all: &terms::All,
    mana: logic::Cost,
    each: impl Into<terms::Count>,
) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::Cast>(),
            change: terms::Change::CostReduction {
                mana,
                per: Some(each.into()),
            },
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::cost;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::costs_less_to_cast_for_each;

    #[test]
    fn test_usage() {
        let ability = costs_less_to_cast_for_each(
            &card_text::all(card_text::spell()),
            cost![1],
            terms::Count::Matching(
                card_text::artifact() & card_text::controlled_by(logic::Players::You),
            ),
        );
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Cast>(),
                change: terms::Change::CostReduction {
                    mana: cost![1],
                    per: Some(terms::Count::Matching(
                        card_text::artifact() & card_text::controlled_by(logic::Players::You),
                    )),
                },
            })
        );
    }
}
