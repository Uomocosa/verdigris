use crate::logic;
use crate::terms;

pub fn text_changes(definition: &logic::CardDefinition) -> Vec<terms::TextChange> {
    let mut instances: std::collections::HashMap<terms::KeywordId, u32> =
        std::collections::HashMap::new();
    definition
        .keywords()
        .flat_map(|keyword| {
            let instance = instances.entry(keyword.id).or_insert(0);
            let current = *instance;
            *instance = current.saturating_add(1);
            keyword.abilities_with_instance(current)
        })
        .filter_map(|modification| match modification {
            terms::Modification::TextChange(change) => Some(*change),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::terms;

    use super::text_changes;

    #[test]
    fn test_usage() {
        let definition =
            cards::instant("Cyclonic Rift", cost![1, U]).keyword(keywords::overload(cost![6, U]));
        assert_eq!(
            text_changes(&definition),
            vec![terms::TextChange {
                when: crate::card_text::cost_of(keywords::overload::ID).was_paid(),
                change: terms::TextChangeKind::ReplaceAllTargetWithEach,
            }]
        );
        let plain = cards::creature(
            "Grizzly Bears",
            cost![1, G],
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(text_changes(&plain), Vec::<terms::TextChange>::new());
    }
}
