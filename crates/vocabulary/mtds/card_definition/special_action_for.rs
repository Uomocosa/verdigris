use crate::logic;
use crate::terms;

pub fn special_action_for(
    definition: &logic::CardDefinition,
    id: terms::KeywordId,
) -> Option<terms::SpecialAction> {
    definition
        .keywords()
        .filter(|keyword| keyword.id == id)
        .flat_map(|keyword| keyword.abilities())
        .find_map(|modification| match modification {
            terms::Modification::SpecialAction(action) => Some(*action),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::special_action_for;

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
        assert_eq!(
            special_action_for(&plain, terms::KeywordId("702.143a/foretell")),
            None,
            "116.2h: a card with no keyword has no special action"
        );
        let with_foretell = plain.keyword(keywords::foretell(cost![1, U]));
        let action = special_action_for(&with_foretell, terms::KeywordId("702.143a/foretell"))
            .expect("702.143a: the foretell action");
        assert_eq!(action.cost.mana, cost![2]);
        assert_eq!(action.functions_in, Some(terms::ZoneName::Hand));
        assert_eq!(
            special_action_for(&with_foretell, terms::KeywordId("702.170a/plot")),
            None,
            "702.170a: the foretell action is not the plot action"
        );
    }
}
