use crate::events;
use crate::logic;
use crate::terms;

pub fn costs_less_to_cast(all: &terms::All, mana: logic::Cost) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::Cast>(),
            change: terms::Change::CostReduction { mana, per: None },
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::cost;
    use crate::events;
    use crate::terms;

    use super::costs_less_to_cast;

    #[test]
    fn test_usage() {
        let ability = costs_less_to_cast(&card_text::all(card_text::spell()), cost![1]);
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Cast>(),
                change: terms::Change::CostReduction {
                    mana: cost![1],
                    per: None,
                },
            })
        );
    }
}
