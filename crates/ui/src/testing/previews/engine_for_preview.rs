use bevy::prelude::Entity;
use verdigris_rule_engine::HAND;
use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS, MockGame, P1, P2};
use verdigris_rule_engine::turns;

use crate::{BoardView, EngineHost, View, testing};

#[must_use]
pub fn engine_for_preview(state: testing::PreviewBoardState) -> EngineHost {
    use testing::PreviewBoardState::{
        BusyBoard, BusyBoardMany, CanAttack, GameOver, GroupedLands, Opening, OpponentPermanents,
        PendingDiscard, PlayableBoard,
    };

    match state {
        BusyBoard => testing::busy_board_engine(),
        BusyBoardMany => testing::busy_board_many_engine(),
        Opening => EngineHost::new_two_player(),
        CanAttack => testing::can_attack_engine(),
        PendingDiscard => {
            let (mut game, players) = MockGame::new([P1.hand([GRIZZLY_BEARS; 8]), P2]);
            let [first, second] = players;
            let _ = game.play([first.end_turn(), second.end_turn()]);
            EngineHost { game, players }
        }
        GameOver => {
            let (game, players) =
                MockGame::builder().turn(4, turns::Step::PrecombatMain).players([
                    P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
                        .hand([GRIZZLY_BEARS; 8]),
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
                    if let Some((player, action)) = host.action_for_choice(chooser, &card, HAND) {
                        let _ = host.submit(player, action);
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
            if let Some(action) =
                BoardView::attack_action(&View::from_snapshot(&board, 0, 0, Vec::new()))
            {
                let _ = host.submit(attacker, action);
            }
            for _ in 0..60 {
                if host.snapshot(0).is_game_over {
                    break;
                }
                host.pass_all();
            }
            host
        }
        GroupedLands => {
            let (game, players) = MockGame::new([
                P1.battlefield([FOREST, FOREST, FOREST, FOREST, FOREST])
                    .battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                    .battlefield_tapped([FOREST]),
                P2,
            ]);
            EngineHost { game, players }
        }
        PlayableBoard => testing::playable_board_engine(),
        OpponentPermanents => {
            let (game, players) = MockGame::new([
                P1.battlefield([FOREST, FOREST, FOREST])
                    .battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
                P2.battlefield([FOREST, FOREST, FOREST])
                    .battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
            ]);
            EngineHost { game, players }
        }
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::turns;

    use crate::View;
    use crate::testing::PreviewBoardState;
    use crate::testing::engine_for_preview;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let board = host.snapshot(0);
        assert_eq!(board.turn_number, 1);
        assert_eq!(board.players.len(), 2);
    }

    #[test]
    fn preview_states_reach_their_board_situations() {
        let mut host = engine_for_preview(PreviewBoardState::PendingDiscard);
        assert!(host.snapshot(0).pending_choice.is_some());

        let mut host = engine_for_preview(PreviewBoardState::GameOver);
        assert!(host.snapshot(0).is_game_over);

        let mut host = engine_for_preview(PreviewBoardState::CanAttack);
        let board = host.snapshot(0);
        assert!(
            crate::BoardView::attack_action(&View::from_snapshot(&board, 0, 0, Vec::new()))
                .is_some()
        );

        let mut host = engine_for_preview(PreviewBoardState::GroupedLands);
        let mine = host.snapshot(0).players.into_iter().next().expect("two players");
        assert_eq!(mine.battlefield.len(), 8);

        let mut host = engine_for_preview(PreviewBoardState::OpponentPermanents);
        let board = host.snapshot(0);
        assert!(board.players.iter().all(|player| player.battlefield.len() == 5));

        let mut host = engine_for_preview(PreviewBoardState::PlayableBoard);
        let board = host.snapshot(0);
        assert_eq!(board.step, turns::Step::DeclareAttackers);
        assert_eq!(board.priority_player, Some(board.players[0].id));
        let growth = board.players[0]
            .hand
            .iter()
            .find(|card| card.name() == "Giant Growth")
            .expect("Giant Growth in the playable hand");
        assert!(growth.is_playable(), "an instant glows in combat");
        let forest = board.players[0]
            .hand
            .iter()
            .find(|card| card.name() == "Forest")
            .expect("Forest in the playable hand");
        assert!(!forest.is_playable(), "a land does not glow in combat");
        let bears = board.players[0]
            .hand
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("Grizzly Bears in the playable hand");
        assert!(
            !bears.is_playable(),
            "a noninstant spell does not glow in combat"
        );
        assert!(
            board.players[0].battlefield.iter().any(verdigris_server::CardSnapshot::is_playable)
        );
        let murder = board.players[0]
            .hand
            .iter()
            .find(|card| card.name() == "Murder")
            .expect("Murder in the playable hand");
        assert!(!murder.is_playable());

        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = host.snapshot(0);
        assert_eq!(board.players[0].battlefield.len(), 11);
        assert_eq!(board.players[1].battlefield.len(), 10);
        assert_eq!(board.players.first().expect("two players").hand.len(), 7);
        assert!(
            board
                .players
                .first()
                .expect("two players")
                .battlefield
                .iter()
                .any(verdigris_server::CardSnapshot::is_tapped)
        );
    }
}
