use crate::events;
use crate::logic;
use crate::terms;

pub fn costs_more_to_cast(all: &terms::All, mana: logic::Cost) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::Cast>(),
            change: terms::Change::CostIncrease { mana },
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::cost;
    use crate::events;
    use crate::terms;

    use super::costs_more_to_cast;

    #[test]
    fn test_usage() {
        let ability = costs_more_to_cast(&card_text::all(card_text::noncreature_spell()), cost![1]);
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Cast>(),
                change: terms::Change::CostIncrease { mana: cost![1] },
            })
        );
    }
}
