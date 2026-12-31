use verdigris_server::MoveKind;

use crate::{BoardView, View};

pub fn annotated_view(view: &BoardView) -> View {
    let mut annotated = view.view.clone();
    let question_open = annotated.question.is_some();
    let mut playable: Vec<u64> = Vec::new();
    let mut candidates: Vec<u64> = Vec::new();
    let mut selected_cards: Vec<u64> = Vec::new();
    for candidate in &annotated.moves {
        match candidate.kind {
            MoveKind::Play
            | MoveKind::Cast
            | MoveKind::Ability
            | MoveKind::Mana
            | MoveKind::Attacker
            | MoveKind::Blocker { .. } => {
                if let Some(card) = candidate.card {
                    playable.push(card);
                }
            }
            MoveKind::Target | MoveKind::Damage => {
                if candidate.kind == MoveKind::Target
                    && let Some(card) = candidate.card
                {
                    candidates.push(card);
                }
                if let Some(card) = candidate.damage_receiver_card {
                    candidates.push(card);
                }
            }
            _ => {}
        }
        if view.selected_moves.contains(&candidate.number) {
            if let Some(card) = candidate.card {
                selected_cards.push(card);
            }
            if let Some(card) = candidate.damage_receiver_card {
                selected_cards.push(card);
            }
        }
    }
    let lifted: Vec<u64> = BoardView::lifted_cards(&annotated, &view.selected_moves);
    for player in &mut annotated.players {
        let cards = player
            .hand
            .iter_mut()
            .chain(player.battlefield.iter_mut())
            .chain(player.graveyard.iter_mut())
            .chain(player.exile.iter_mut())
            .chain(player.command_zone.iter_mut())
            .chain(player.library.iter_mut());
        for card in cards {
            BoardView::annotate_card(
                card,
                card.id,
                question_open,
                &playable,
                &candidates,
                &selected_cards,
                &lifted,
            );
        }
    }
    annotated
}

#[cfg(test)]
mod tests {
    use super::annotated_view;
    use crate::{BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let annotated = annotated_view(&view);
        assert_eq!(annotated.players.len(), 2);
        let playable_in_hand =
            annotated.players[0].hand.iter().filter(|card| card.is_playable()).count();
        assert!(
            playable_in_hand > 0,
            "a land or spell in the opening hand glows blue"
        );
    }
    #[test]
    fn glow_flags_follow_the_open_question() {
        use verdigris_rule_engine::HAND;
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{
            FOREST, GIANT_GROWTH, GRIZZLY_BEARS, MockGame, P1, P2,
        };

        use crate::testing;

        let quiet = testing::stack_board();
        assert!(
            quiet.view.question.is_none(),
            "the stack board asks nothing"
        );
        let annotated = annotated_view(&quiet);
        for player in &annotated.players {
            for card in &player.battlefield {
                assert!(
                    !card.is_selected(),
                    "{} must not glow orange with no question",
                    card.name()
                );
            }
        }

        let (mut game, players) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, FOREST]).hand([GIANT_GROWTH]).mana_pool(mana![G]),
            P2,
        ]);
        let [growth] = game
            .player(players[0])
            .cards_in(HAND)
            .exactly::<1>(GIANT_GROWTH)
            .expect("one Giant Growth");
        let _ = game.play([players[0].cast(growth)]);
        let mut board = testing::board_from(game, players);
        assert!(board.view.question.is_some(), "choosing the Growth target");
        let annotated = annotated_view(&board);
        for card in &annotated.players[0].battlefield {
            if card.name() == "Grizzly Bears" {
                assert!(card.is_selected(), "the one candidate glows orange");
                assert!(!card.is_dimmed());
            } else {
                assert!(!card.is_selected(), "{} is no candidate", card.name());
                assert!(
                    card.is_dimmed(),
                    "{} darkens while the question is open",
                    card.name()
                );
            }
        }
        let _ = &mut board;
    }
}
