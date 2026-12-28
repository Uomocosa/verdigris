use crate::logic;
use crate::terms;

pub fn special_actions(definition: &logic::CardDefinition) -> Vec<terms::SpecialAction> {
    definition
        .keywords()
        .flat_map(|keyword| keyword.abilities())
        .filter_map(|modification| match modification {
            terms::Modification::SpecialAction(action) => Some(*action),
            _ => None,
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

    use super::special_actions;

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
        assert_eq!(special_actions(&plain), Vec::new());
        let with_foretell = plain.keyword(keywords::foretell(cost![1, U]));
        let actions = special_actions(&with_foretell);
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].cost.mana, cost![2]);
        assert_eq!(actions[0].functions_in, Some(terms::ZoneName::Hand));
    }
}
