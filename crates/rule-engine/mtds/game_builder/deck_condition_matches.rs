use crate::cards;
use crate::testing;

pub fn deck_condition_matches(
    condition: &magic_vocabulary::logic::Condition,
    subject: Option<&cards::CardDefinition>,
    deck: &[cards::CardDefinition],
) -> bool {
    match condition {
        magic_vocabulary::logic::Condition::True => true,
        magic_vocabulary::logic::Condition::All(children) => children
            .iter()
            .all(|child| testing::GameBuilder::deck_condition_matches(child, subject, deck)),
        magic_vocabulary::logic::Condition::Any(children) => children
            .iter()
            .any(|child| testing::GameBuilder::deck_condition_matches(child, subject, deck)),
        magic_vocabulary::logic::Condition::Not(child) => {
            !testing::GameBuilder::deck_condition_matches(child, subject, deck)
        }
        magic_vocabulary::logic::Condition::Of(_, inner) => {
            testing::GameBuilder::deck_condition_matches(inner, subject, deck)
        }
        magic_vocabulary::logic::Condition::CountOf(inner, comparison) => {
            let matching = deck
                .iter()
                .filter(|card| {
                    testing::GameBuilder::deck_condition_matches(inner, Some(card), deck)
                })
                .count();
            let matching = i32::try_from(matching).unwrap_or(i32::MAX);
            comparison.holds(matching)
        }
        magic_vocabulary::logic::Condition::InZone(zone, _)
        | magic_vocabulary::logic::Condition::InZoneOf(zone, _) => {
            *zone == magic_vocabulary::terms::ZoneName::Library
        }
        magic_vocabulary::logic::Condition::Characteristic(characteristic, comparison) => {
            let value = subject.and_then(|definition| match characteristic {
                magic_vocabulary::terms::Characteristic::Power => {
                    definition.front().power_toughness.map(|power_toughness| power_toughness.power)
                }
                magic_vocabulary::terms::Characteristic::Toughness => definition
                    .front()
                    .power_toughness
                    .map(|power_toughness| power_toughness.toughness),
                magic_vocabulary::terms::Characteristic::ManaValue => {
                    Some(i32::try_from(definition.front().cost.mana_value()).unwrap_or(i32::MAX))
                }
                magic_vocabulary::terms::Characteristic::Loyalty => definition
                    .front()
                    .loyalty
                    .map(|loyalty| i32::try_from(loyalty).unwrap_or(i32::MAX)),
            });
            value.is_some_and(|value| comparison.holds(value))
        }
        _ => subject.is_some_and(|definition| {
            testing::GameBuilder::condition_matches(condition, definition)
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::*;
    use magic_vocabulary::logic::Comparison;
    use magic_vocabulary::logic::Condition;
    use magic_vocabulary::terms::CardType;
    use magic_vocabulary::terms::Characteristic;

    use super::deck_condition_matches;

    #[test]
    fn test_usage() {
        let bears = (GRIZZLY_BEARS.definition)();
        let deck = vec![bears.clone()];
        assert!(
            deck_condition_matches(&Condition::True, None, &deck),
            "103.2b: true"
        );
        assert!(
            deck_condition_matches(
                &Condition::CountOf(
                    Box::new(Condition::CardType(CardType::Creature)),
                    Comparison::Exactly(1),
                ),
                None,
                &deck,
            ),
            "103.2b: one creature card in the starting deck"
        );
        assert!(
            deck_condition_matches(
                &Condition::Characteristic(Characteristic::ManaValue, Comparison::Exactly(2)),
                Some(&bears),
                &deck,
            ),
            "702.139a: Grizzly Bears has mana value 2"
        );
    }
}
