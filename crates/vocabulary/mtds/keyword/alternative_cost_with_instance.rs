use crate::logic;
use crate::terms;

pub fn alternative_cost_with_instance(
    keyword: &logic::Keyword,
    instance: u32,
) -> Option<terms::AlternativeCost> {
    keyword.alternative_cost().map(|mut cost| {
        cost.instance = instance;
        cost
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text::{instant, sorcery};
    use crate::cost;
    use crate::keywords;
    use crate::spell_being_cast;
    use crate::terms;

    use super::alternative_cost_with_instance;

    #[test]
    fn test_usage() {
        let flashback = keywords::flashback(cost![2, U]);
        assert_eq!(
            alternative_cost_with_instance(&flashback, 1),
            Some(terms::AlternativeCost {
                instance: 1,
                condition: Some(spell_being_cast().is_a(instant() | sorcery())),
                ..terms::AlternativeCost::mana_only(
                    terms::KeywordId("702.34a/flashback"),
                    cost![2, U],
                    terms::ZoneName::Graveyard,
                )
            })
        );
        let kicker = keywords::kicker(cost![1, U]);
        assert_eq!(alternative_cost_with_instance(&kicker, 1), None);
    }
}
