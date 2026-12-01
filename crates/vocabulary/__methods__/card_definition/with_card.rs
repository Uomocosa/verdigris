use crate::terms;
use std::collections::HashSet;

use crate::cards;
use crate::effects;
use crate::rules;

pub fn with_card(definition: cards::CardDefinition, module: &'static str) -> cards::CardDefinition {
    let card = module.rsplit("::").next().map_or(module, |card| card);
    let mut definition = definition;
    let stamped_text: Vec<terms::Ability> =
        definition.text.drain(..).map(|ability| ability.with_card(card)).collect();
    definition.text = stamped_text;
    let mut stamped = HashSet::new();
    for ability in &definition.text {
        if let terms::Ability::Static(terms::StaticAbility::Continuous(continuous)) = ability
            && let effects::Modification::Rule(rules::RuleChange {
                change: rules::Change::Restrict { restriction, .. },
                ..
            }) = &continuous.modification
            && restriction.id.card == card
        {
            assert!(
                stamped.insert((restriction.id.kind, restriction.id.event)),
                "card {card} stamps {} on {} twice; write one RestrictionId by hand",
                restriction.id.kind,
                *restriction.id.event,
            );
        }
    }
    definition
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::cards;
    use crate::creature;
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::traits::event::Event;

    use super::with_card;

    #[test]
    fn test_usage() {
        let definition = with_card(
            cards::creature(
                "Test",
                cards::Cost {
                    generic: 2,
                    ..cards::Cost::default()
                },
                cards::PowerToughness {
                    power: 1,
                    toughness: 1,
                },
            )
            .abilities([
                terms::Ability::from(
                    card_text::all(creature()).cant::<events::Draw>(events::Draw::PLAYER),
                ),
                terms::Ability::from(
                    card_text::all(creature())
                        .restriction::<events::Draw>(events::Draw::PLAYER, rules::Condition::True),
                ),
            ]),
            "some::test_module",
        );
        let mut stamped = definition.continuous_abilities().filter_map(|continuous| {
            match &continuous.modification {
                effects::Modification::Rule(rules::RuleChange {
                    change: rules::Change::Restrict { restriction, .. },
                    ..
                }) => Some(restriction.id),
                _ => None,
            }
        });
        assert_eq!(
            stamped.next(),
            Some(rules::RestrictionId {
                card: "test_module",
                kind: "cant",
                event: events::Draw::ID,
            })
        );
        assert_eq!(
            stamped.next(),
            Some(rules::RestrictionId {
                card: "test_module",
                kind: "restriction",
                event: events::Draw::ID,
            })
        );
        assert_eq!(stamped.next(), None);
    }
}
