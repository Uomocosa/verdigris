use crate::keywords;
use crate::logic;
use crate::terms;

pub fn prototype_abilities(definition: &logic::CardDefinition) -> Vec<terms::PrototypeAbility> {
    definition
        .keywords()
        .filter(|keyword| keyword.id == keywords::PROTOTYPE)
        .filter_map(|keyword| {
            let cost = keyword.abilities.iter().find_map(|modification| match modification {
                terms::Modification::Cost(cost) if cost.form == terms::CastFormKind::Prototype => {
                    Some((**cost).clone())
                }
                _ => None,
            })?;
            Some(terms::PrototypeAbility::new(
                keyword.id,
                cost.pay.mana,
                cost.prototype_power_toughness?,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::pt;
    use crate::terms;

    use super::prototype_abilities;

    #[test]
    fn test_usage() {
        let plain = cards::creature("Grizzly Bears", logic::Mana::default(), pt!(2, 2));
        assert_eq!(prototype_abilities(&plain), Vec::new());
        let with_prototype = plain.keyword(keywords::prototype(cost![3, G, G], pt!(3, 5)));
        assert_eq!(
            prototype_abilities(&with_prototype),
            vec![terms::PrototypeAbility::new(
                terms::KeywordId("702.160a/prototype"),
                cost![3, G, G],
                pt!(3, 5)
            )]
        );
    }
}
