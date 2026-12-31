use bevy::prelude::Entity;
use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};
use verdigris_rule_engine::turns;

use crate::EngineHost;

pub fn game_over_engine() -> EngineHost {
    let (game, players) = MockGame::builder().turn(4, turns::Step::PrecombatMain).players([
        P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS]).hand([GRIZZLY_BEARS; 8]),
        P2.life(4),
    ]);
    let mut host = EngineHost { game, players };
    host.game.tick();
    let [attacker, _] = host.players;
    for _ in 0..120 {
        let board = host.snapshot(0);
        if board.is_game_over {
            break;
        }
        if let Some(choice) = &board.pending_choice {
            let chooser = *choice.player();
            let card = board
                .players
                .iter()
                .find(|seat| seat.id == chooser)
                .and_then(|seat| seat.hand.last())
                .expect("a card in the chooser's hand")
                .clone();
            let _ = card;
            if let Some(player) =
                host.players.into_iter().find(|seat| Entity::from(*seat) == chooser)
            {
                let chosen = card.entity;
                let _ = host.submit(
                    player,
                    verdigris_rule_engine::actions::Action::Choose(vec![chosen]),
                );
            }
            continue;
        }
        if board.turn_number >= 5
            && board.step == turns::Step::DeclareAttackers
            && board.active_player == Entity::from(attacker)
            && board.priority_player == Some(Entity::from(attacker))
        {
            break;
        }
        host.pass_all();
    }
    let board = host.snapshot(0);
    let attackers: Vec<Entity> = board.players[0]
        .battlefield
        .iter()
        .filter(|card| !card.is_tapped() && card.power_toughness().is_some())
        .map(|card| card.entity)
        .collect();
    if !attackers.is_empty() {
        let _ = host.submit(
            attacker,
            verdigris_rule_engine::actions::Action::DeclareAttackers(attackers),
        );
    }
    for _ in 0..60 {
        if host.snapshot(0).is_game_over {
            break;
        }
        host.pass_all();
    }
    host
}

#[cfg(test)]
mod tests {
    use super::game_over_engine;

    #[test]
    fn test_usage() {
        let mut host = game_over_engine();
        assert!(host.snapshot(0).is_game_over);
    }
}
