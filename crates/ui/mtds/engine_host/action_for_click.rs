use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::zones;

use crate::{CardSnapshot, EngineHost};

pub fn action_for_click(
    host: &EngineHost,
    player: Entity,
    card: &CardSnapshot,
    zone: impl Into<zones::ZoneName>,
) -> Option<(testing::TestPlayer, actions::Action)> {
    let zone = zone.into();
    if let Some(answer) = host.action_for_choice(player, card, zone) {
        return Some(answer);
    }
    let holder = host.game.priority_player()?;
    if *holder != player {
        return None;
    }
    let seat = host.acting_player()?;
    let action = card.click_action(zone, true)?;
    Some((seat, action))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::actions;
    use verdigris_rule_engine::zones;

    use crate::{CardSnapshot, EngineHost};

    use super::action_for_click;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, opponent] = host.players;
        let hand = CardSnapshot::from_zone(&mut host.game, player, zones::ZoneName::Hand, player);
        let forest = hand.iter().find(|card| card.is_land()).expect("a Forest");

        assert_eq!(
            action_for_click(&host, Entity::from(player), forest, zones::ZoneName::Hand),
            Some((player, actions::Action::Play(forest.entity)))
        );
        assert_eq!(
            action_for_click(&host, Entity::from(opponent), forest, zones::ZoneName::Hand),
            None,
        );
    }
}
