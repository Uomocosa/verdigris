use crate::events;
use crate::logic;
use crate::terms;

pub fn turned_up_modifications(
    definition: &logic::CardDefinition,
    cause: &terms::EventId,
) -> Vec<terms::TurnedUpModification> {
    let from_face_down_ability: Vec<terms::TurnedUpModification> = definition
        .face_down_abilities()
        .into_iter()
        .filter(|ability| ability.turn_up_cause == *cause)
        .flat_map(|ability| ability.turned_up)
        .collect();
    let from_printed_text: Vec<terms::TurnedUpModification> = definition
        .replacement_abilities()
        .filter_map(|replacement| {
            let terms::Replacement::Rule(change) = replacement;
            if change.target != terms::Target::event::<events::TurnFaceUp>() {
                return None;
            }
            match &change.change {
                terms::Change::Modify {
                    modification: terms::EnteringModification::EntersWithCounters(amount),
                    when: logic::Condition::True,
                    ..
                } => Some(terms::TurnedUpModification::PutCounters(amount.clone())),
                _ => None,
            }
        })
        .collect();
    [
        from_face_down_ability.as_slice(),
        from_printed_text.as_slice(),
    ]
    .into_iter()
    .flatten()
    .cloned()
    .collect()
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
        let morph_cause = terms::EventId("702.37e/turn-face-up");
        assert_eq!(turned_up_modifications(&plain, &morph_cause), Vec::new());
        let with_megamorph = plain.keyword(keywords::megamorph(cost![1, G]));
        assert_eq!(
            turned_up_modifications(&with_megamorph, &terms::EventId("702.37b/turn-face-up")),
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
