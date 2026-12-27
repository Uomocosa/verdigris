use crate::logic;
use crate::terms;

pub fn alternative_cast_costs_from(
    definition: &logic::CardDefinition,
    zone: terms::ZoneName,
) -> Vec<terms::ActionCost> {
    let mut costs: Vec<terms::ActionCost> = Vec::new();
    let mut instances: std::collections::HashMap<terms::KeywordId, u32> =
        std::collections::HashMap::new();
    for keyword in definition.keywords() {
        let instance = instances.entry(keyword.id).or_insert(0);
        let current = *instance;
        *instance = current.saturating_add(1);
        if let Some(alternative) = keyword.alternative_cost_with_instance(current)
            && alternative.turn_up_cost.is_none()
            && alternative.from == Some(zone)
            && !costs.contains(&alternative)
        {
            costs.push(alternative);
        }
    }
    costs
}

#[cfg(test)]
mod tests {
    use crate::card_text::{cards, pay};
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::alternative_cast_costs_from;

    #[test]
    fn test_usage() {
        let definition = cards::instant("Think Twice", logic::Mana::default())
            .keyword(keywords::flashback(logic::Mana::default()))
            .keyword(keywords::escape(pay(logic::Mana::default())));
        let from_graveyard = alternative_cast_costs_from(&definition, terms::ZoneName::Graveyard);
        assert_eq!(from_graveyard.len(), 2);
        assert_eq!(from_graveyard[0].id, terms::KeywordId("702.34a/flashback"));
        assert_eq!(from_graveyard[1].id, terms::KeywordId("702.138a/escape"));
        assert_eq!(
            alternative_cast_costs_from(&definition, terms::ZoneName::Hand),
            Vec::new()
        );
        let djinn = cards::creature(
            "Djinn of Fool's Fall",
            logic::Mana::default(),
            terms::PowerToughness {
                power: 4,
                toughness: 3,
            },
        )
        .keyword(keywords::plot(cost![3, U]));
        let from_exile = alternative_cast_costs_from(&djinn, terms::ZoneName::Exile);
        assert_eq!(from_exile.len(), 1);
        assert_eq!(from_exile[0].id, terms::KeywordId("702.170a/plot"));
        assert_eq!(from_exile[0].pay.mana, logic::Mana::default());
        assert!(from_exile[0].condition.is_some());
        let saw_it = cards::instant("Saw It Coming", logic::Mana::default())
            .keyword(keywords::foretell(cost![1, U]));
        let from_exile = alternative_cast_costs_from(&saw_it, terms::ZoneName::Exile);
        assert_eq!(from_exile.len(), 1);
        assert_eq!(from_exile[0].id, terms::KeywordId("702.143a/foretell"));
        assert_eq!(from_exile[0].pay.mana, cost![1, U]);
        assert!(from_exile[0].condition.is_some());
    }
}
