use verdigris_rule_engine::actions;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::zones;

use crate::CardSnapshot;

pub fn click_action(
    card: &CardSnapshot,
    zone: impl Into<zones::ZoneName>,
    is_acting_player: bool,
) -> Option<actions::Action> {
    let zone = zone.into();
    if !is_acting_player {
        return None;
    }
    match zone {
        zones::ZoneName::Hand if card.is_land() => Some(actions::Action::Play(card.entity)),
        zones::ZoneName::Hand => Some(actions::Action::cast(card.entity)),
        zones::ZoneName::Battlefield if card.is_land() && !card.is_tapped() => {
            Some(actions::Action::ActivateManaAbility {
                source: card.entity,
                produces: cards::ManaType::from(cards::Color::Green),
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::actions;
    use verdigris_rule_engine::cards;
    use verdigris_rule_engine::{BATTLEFIELD, HAND};

    use crate::{CardSnapshot, CardVisibility, EngineHost};

    use super::click_action;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let cards = CardSnapshot::from_zone(&mut host.game, player, HAND, player);
        let forest = cards.iter().find(|card| card.is_land()).expect("a Forest");
        let bears = cards.iter().find(|card| !card.is_land()).expect("Grizzly Bears");

        assert_eq!(
            click_action(forest, HAND, true),
            Some(actions::Action::Play(forest.entity))
        );
        assert_eq!(
            click_action(bears, HAND, true),
            Some(actions::Action::cast(bears.entity))
        );
        assert_eq!(click_action(forest, HAND, false), None);
        assert_eq!(
            click_action(forest, BATTLEFIELD, true),
            Some(actions::Action::ActivateManaAbility {
                source: forest.entity,
                produces: cards::ManaType::from(cards::Color::Green),
            })
        );
        let tapped_forest = CardSnapshot::from_engine(
            forest.entity,
            forest.definition.clone(),
            None,
            None,
            None,
            None,
            CardVisibility::Front,
            true,
            false,
        );
        assert_eq!(click_action(&tapped_forest, BATTLEFIELD, true), None);
    }
}
