use bevy::prelude::Entity;
use verdigris_rule_engine::HAND;
use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS, MockGame, P1, P2};
use verdigris_rule_engine::turns;

use crate::{BoardView, EngineHost, testing};

#[must_use]
pub fn engine_for_preview(state: testing::PreviewBoardState) -> EngineHost {
    use testing::PreviewBoardState::{
        BusyBoard, BusyBoardMany, CanAttack, GameOver, GroupedLands, Opening, OpponentPermanents,
        PendingDiscard,
    };

    match state {
        BusyBoard => testing::busy_board_engine(),
        BusyBoardMany => testing::busy_board_many_engine(),
        Opening => EngineHost::new_two_player(),
        CanAttack => {
            let (game, players) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
            let mut host = EngineHost { game, players };
            host.game.tick();
            let [player, _] = host.players;
            for _ in 0..100 {
                let board = host.snapshot();
                if board.turn_number >= 3
                    && board.active_player == Entity::from(player)
                    && board.step == turns::Step::DeclareAttackers
                {
                    break;
                }
                host.pass_all();
            }
            host
        }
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
                let board = host.snapshot();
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
            let board = host.snapshot();
            if let Some(action) = BoardView::attack_action(&board) {
                let _ = host.submit(attacker, action);
            }
            for _ in 0..60 {
                if host.snapshot().is_game_over {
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
    use crate::testing::PreviewBoardState;
    use crate::testing::engine_for_preview;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let board = host.snapshot();
        assert_eq!(board.turn_number, 1);
        assert_eq!(board.players.len(), 2);
    }

    #[test]
    fn preview_states_reach_their_board_situations() {
        let mut host = engine_for_preview(PreviewBoardState::PendingDiscard);
        assert!(host.snapshot().pending_choice.is_some());

        let mut host = engine_for_preview(PreviewBoardState::GameOver);
        assert!(host.snapshot().is_game_over);

        let mut host = engine_for_preview(PreviewBoardState::CanAttack);
        let board = host.snapshot();
        assert!(crate::BoardView::attack_action(&board).is_some());

        let mut host = engine_for_preview(PreviewBoardState::GroupedLands);
        let mine = host.snapshot().players.into_iter().next().expect("two players");
        assert_eq!(mine.battlefield.len(), 8);

        let mut host = engine_for_preview(PreviewBoardState::OpponentPermanents);
        let board = host.snapshot();
        assert!(board.players.iter().all(|player| player.battlefield.len() == 5));

        let mut host = engine_for_preview(PreviewBoardState::BusyBoard);
        let board = host.snapshot();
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
                .any(crate::CardSnapshot::is_tapped)
        );
    }
}
