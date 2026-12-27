use crate::events;
use crate::logic;
use crate::terms;

pub fn turned_up_modifications(
    definition: &logic::CardDefinition,
    cause: &terms::EventId,
) -> Vec<terms::TurnedUpModification> {
    fn applies(when: &logic::Condition, cause: &terms::EventId) -> bool {
        match when {
            logic::Condition::True => true,
            logic::Condition::CausedBy(named) => named == cause,
            logic::Condition::All(conditions) => {
                conditions.iter().all(|condition| applies(condition, cause))
            }
            logic::Condition::Any(conditions) => {
                conditions.iter().any(|condition| applies(condition, cause))
            }
            logic::Condition::Of(_, inner) => applies(inner, cause),
            logic::Condition::PaidAdditionalCost(id, _)
            | logic::Condition::PaidAlternativeCost(id, _) => **id == **cause,
            _ => false,
        }
    }
    fn counter(
        change: &terms::RuleChange,
        cause: &terms::EventId,
    ) -> Option<terms::TurnedUpModification> {
        if change.target != terms::Target::event::<events::TurnFaceUp>() {
            return None;
        }
        match &change.change {
            terms::Change::Modify {
                modification: terms::EnteringModification::EntersWithCounters(amount),
                when,
                ..
            } if applies(when, cause) => {
                Some(terms::TurnedUpModification::PutCounters(amount.clone()))
            }
            _ => None,
        }
    }
    let from_text: Vec<terms::TurnedUpModification> = definition
        .replacement_abilities()
        .filter_map(|replacement| {
            let terms::Replacement::Rule(change) = replacement;
            counter(change, cause)
        })
        .collect();
    let mut instances: std::collections::HashMap<terms::KeywordId, u32> =
        std::collections::HashMap::new();
    let from_keywords: Vec<terms::TurnedUpModification> = definition
        .keywords()
        .flat_map(|keyword| {
            let instance = instances.entry(keyword.id).or_insert(0);
            let current = *instance;
            *instance = current.saturating_add(1);
            keyword.abilities_with_instance(current)
        })
        .filter_map(|modification| match modification {
            terms::Modification::Rule(change) => counter(&change, cause),
            _ => None,
        })
        .collect();
    [from_text.as_slice(), from_keywords.as_slice()].into_iter().flatten().cloned().collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::turned_up_modifications;

    #[test]
    fn test_usage() {
        let plain = cards::creature(
            "Grizzly Bears",
            logic::Cost::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        let morph_cause = terms::EventId("702.37a/morph");
        assert_eq!(turned_up_modifications(&plain, &morph_cause), Vec::new());
        let with_megamorph = plain.keyword(keywords::megamorph(cost![1, G]));
        assert_eq!(
            turned_up_modifications(&with_megamorph, &terms::EventId("702.37b/megamorph")),
            vec![terms::TurnedUpModification::PutCounters(
                1 * crate::PLUS_ONE_PLUS_ONE
            )],
            "702.37b: the counter applies when its megamorph cost was paid"
        );
        assert_eq!(
            turned_up_modifications(&with_megamorph, &morph_cause),
            Vec::new(),
            "702.37b: turned face up another way, no counter"
        );
    }
}
