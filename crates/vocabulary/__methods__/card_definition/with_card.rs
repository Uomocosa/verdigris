use crate::logic;
use crate::terms;
use std::collections::HashSet;

pub fn with_card(definition: logic::CardDefinition, module: &'static str) -> logic::CardDefinition {
    let card = module.rsplit("::").next().map_or(module, |card| card);
    let mut definition = definition;
    let stamped_text: Vec<logic::Ability> =
        definition.text.drain(..).map(|ability| ability.with_card(card)).collect();
    definition.text = stamped_text;
    let mut stamped = HashSet::new();
    for ability in &definition.text {
        if let logic::Ability::Static(terms::StaticAbility::Continuous(continuous)) = ability
            && let terms::Modification::Rule(terms::RuleChange {
                change: terms::Change::Restrict { restriction, .. },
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
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use crate::card_text::cards;

    use crate::card_text;

    use crate::creature;
    use crate::events;

    use super::with_card;

    #[test]
    fn test_usage() {
        let definition = with_card(
            cards::creature(
                "Test",
                logic::Cost {
                    generic: 2,
                    ..logic::Cost::default()
                },
                terms::PowerToughness {
                    power: 1,
                    toughness: 1,
                },
            )
            .abilities([
                logic::Ability::from(
                    card_text::all(creature()).cant::<events::Draw>(events::Draw::PLAYER),
                ),
                logic::Ability::from(
                    card_text::all(creature())
                        .restriction::<events::Draw>(events::Draw::PLAYER, logic::Condition::True),
                ),
            ]),
            "some::test_module",
        );
        let mut stamped = definition.continuous_abilities().filter_map(|continuous| {
            match &continuous.modification {
                terms::Modification::Rule(terms::RuleChange {
                    change: terms::Change::Restrict { restriction, .. },
                    ..
                }) => Some(restriction.id),
                _ => None,
            }
        });
        assert_eq!(
            stamped.next(),
            Some(logic::RestrictionId {
                card: "test_module",
                kind: "cant",
                event: events::Draw::ID,
            })
        );
        assert_eq!(
            stamped.next(),
            Some(logic::RestrictionId {
                card: "test_module",
                kind: "restriction",
                event: events::Draw::ID,
            })
        );
        assert_eq!(stamped.next(), None);
    }
}
