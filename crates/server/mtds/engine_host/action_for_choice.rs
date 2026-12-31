use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::events;
use verdigris_rule_engine::zones;

use crate::{CardSnapshot, EngineHost};

pub fn action_for_choice(
    host: &EngineHost,
    player: Entity,
    card: &CardSnapshot,
    zone: impl Into<zones::ZoneName>,
) -> Option<(verdigris_rule_engine::testing::TestPlayer, actions::Action)> {
    let zone = zone.into();
    let actions::Choice::Pick(pick) = &host.game.pending_choice()? else {
        return None;
    };
    if pick.id != events::discard::CHOOSE_DISCARDS || zone != zones::ZoneName::Hand {
        return None;
    }
    let chooser: Entity = *pick.player;
    if chooser != player {
        return None;
    }
    let seat = host.players.into_iter().find(|seat| Entity::from(*seat) == chooser)?;
    Some((seat, actions::Action::Choose(vec![card.entity])))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::HAND;
    use verdigris_rule_engine::actions;
    use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};

    use crate::EngineHost;

    use super::action_for_choice;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let card = host
            .snapshot(0)
            .players
            .first()
            .and_then(|seat| seat.hand.first())
            .expect("a card in hand")
            .clone();
        assert_eq!(
            action_for_choice(&host, Entity::from(host.players[0]), &card, HAND),
            None,
            "no choice is pending at startup"
        );

        let (mut game, players) = MockGame::new([P1.hand([GRIZZLY_BEARS; 8]), P2]);
        let [first, second] = players;
        game.play([first.end_turn(), second.end_turn()]).expect("turn ends");
        let mut host = EngineHost { game, players };
        assert!(host.game.pending_choice().is_some());
        let chooser: Entity = *host.game.pending_choice().expect("a pending choice").player();
        assert_eq!(chooser, Entity::from(first));
        let chosen = host
            .snapshot(0)
            .players
            .first()
            .and_then(|seat| seat.hand.first())
            .expect("a card in hand")
            .clone();
        assert_eq!(
            action_for_choice(&host, Entity::from(first), &chosen, HAND),
            Some((first, actions::Action::Choose(vec![chosen.entity])))
        );
        assert_eq!(
            action_for_choice(&host, Entity::from(second), &chosen, HAND),
            None
        );
        assert_eq!(
            action_for_choice(
                &host,
                Entity::from(first),
                &chosen,
                verdigris_rule_engine::BATTLEFIELD
            ),
            None
        );
    }
}
