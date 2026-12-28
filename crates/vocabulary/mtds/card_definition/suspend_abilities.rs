use crate::logic;
use crate::terms;

pub fn suspend_abilities(definition: &logic::CardDefinition) -> Vec<terms::SuspendAbility> {
    definition
        .keywords()
        .filter(|keyword| keyword.id == terms::KeywordId("702.62a/suspend"))
        .filter_map(|keyword| {
            let (amount, suspend_cost) = *keyword.params::<(i32, logic::Mana)>()?;
            Some(terms::SuspendAbility {
                id: keyword.id,
                amount: terms::KeywordAmount(amount),
                suspend_cost,
                cast: terms::ActionCost {
                    form: terms::CastFormKind::Alternative,
                    id: keyword.id,
                    instance: 0,
                    pay: logic::Cost {
                        mana: logic::Mana::default(),
                        parts: Vec::new(),
                    },
                    condition: None,
                    from: Some(terms::ZoneName::Exile),
                    listed: None,
                    turn_up_cost: None,
                    target: None,
                    to_graveyard_if_not_cast: false,

                    rather_than: Some(terms::MANA_COST),
                    when: terms::AdditionalCostWhen::Announced,
                    repeatable: false,
                },
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::suspend_abilities;

    #[test]
    fn test_usage() {
        let plain = cards::creature(
            "Grizzly Bears",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(suspend_abilities(&plain), Vec::new());
        let with_suspend = plain.keyword(keywords::suspend(4, cost![U]));
        let abilities = suspend_abilities(&with_suspend);
        assert_eq!(abilities.len(), 1);
        assert_eq!(abilities[0].id, terms::KeywordId("702.62a/suspend"));
        assert_eq!(abilities[0].amount, terms::KeywordAmount(4));
        assert_eq!(abilities[0].suspend_cost, cost![U]);
        assert_eq!(abilities[0].cast.from, Some(terms::ZoneName::Exile));
        assert_eq!(abilities[0].cast.pay.mana, logic::Mana::default());
    }
}
