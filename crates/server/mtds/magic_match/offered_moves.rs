use bevy::prelude::Entity;
use verdigris_rule_engine::actions;

use crate::magic_match;
use crate::{BoardSnapshot, MagicMatch, MoveKind, NumberedMove};

pub fn offered_moves(
    game: &mut MagicMatch,
    seat: u32,
    board: &BoardSnapshot,
) -> (Vec<NumberedMove>, Vec<magic_match::OfferedMove>) {
    let mut numbered: Vec<NumberedMove> = Vec::new();
    let mut offered: Vec<magic_match::OfferedMove> = Vec::new();
    if board.is_game_over || seat > 1 {
        return (numbered, offered);
    }
    let Some(seat_player) = game.host.players.get(usize::try_from(seat).unwrap_or(0)).copied()
    else {
        return (numbered, offered);
    };
    let player_entity = Entity::from(seat_player);
    let push_offer = |offer: magic_match::ChoiceOffer,
                      numbered: &mut Vec<NumberedMove>,
                      offered: &mut Vec<magic_match::OfferedMove>| {
        let number = u32::try_from(offered.len()).unwrap_or(u32::MAX);
        offered.push(magic_match::OfferedMove {
            number,
            seat,
            prepared: offer.prepared,
            kind: offer.kind,
        });
        numbered.push(NumberedMove {
            number,
            text: offer.text,
            card: offer.card,
            kind: offer.kind,
        });
    };
    let concede = |numbered: &mut Vec<NumberedMove>,
                   offered: &mut Vec<magic_match::OfferedMove>| {
        push_offer(
            magic_match::ChoiceOffer {
                prepared: magic_match::PreparedMove::Action(actions::Action::Concede),
                text: "Concede".to_owned(),
                card: None,
                kind: MoveKind::Concede,
            },
            numbered,
            offered,
        );
    };
    if let Some(choice) = &board.pending_choice {
        if *choice.player() != player_entity {
            concede(&mut numbered, &mut offered);
            return (numbered, offered);
        }
        return game.choice_moves(seat, board);
    }
    if board.priority_player != Some(player_entity) {
        if board.priority_player.is_none() && board.active_player == player_entity {
            push_offer(
                magic_match::ChoiceOffer {
                    prepared: magic_match::PreparedMove::Action(actions::Action::PassPriority),
                    text: "Pass".to_owned(),
                    card: None,
                    kind: MoveKind::Pass,
                },
                &mut numbered,
                &mut offered,
            );
        }
        concede(&mut numbered, &mut offered);
        return (numbered, offered);
    }
    let legal = game.host.game.read_rules(|_answers, legal| legal.clone()).unwrap_or_default();
    let (legal_offers, has_pass, has_concede) = game.legal_offers(board, seat, &legal);
    for offer in legal_offers {
        push_offer(offer, &mut numbered, &mut offered);
    }
    for offer in game.mana_moves(board, seat) {
        push_offer(
            magic_match::ChoiceOffer {
                prepared: magic_match::PreparedMove::Action(offer.action),
                text: offer.text,
                card: Some(offer.card),
                kind: MoveKind::Mana,
            },
            &mut numbered,
            &mut offered,
        );
    }
    for offer in game.combat_offers(board, &legal) {
        push_offer(offer, &mut numbered, &mut offered);
    }
    if has_pass {
        push_offer(
            magic_match::ChoiceOffer {
                prepared: magic_match::PreparedMove::Action(actions::Action::PassPriority),
                text: "Pass".to_owned(),
                card: None,
                kind: MoveKind::Pass,
            },
            &mut numbered,
            &mut offered,
        );
    }
    if has_concede || !board.is_game_over {
        concede(&mut numbered, &mut offered);
    }
    (numbered, offered)
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch, MoveKind};

    use super::offered_moves;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let seat = game.starting_seat;
        let board = game.host.snapshot(usize::try_from(seat).expect("a seat"));
        let (numbered, offered) = offered_moves(&mut game, seat, &board);
        assert_eq!(numbered.len(), offered.len());
        assert!(numbered.iter().any(|candidate| candidate.kind == MoveKind::Pass));
        assert!(numbered.iter().any(|candidate| candidate.kind == MoveKind::Concede));
        let other = 1 - seat;
        let other_board = game.host.snapshot(usize::try_from(other).expect("a seat"));
        let (other_numbered, _) = offered_moves(&mut game, other, &other_board);
        assert_eq!(
            other_numbered.len(),
            1,
            "the seat that is not asked may only concede yet"
        );
        assert_eq!(other_numbered[0].kind, MoveKind::Concede);
    }

    #[test]
    fn order_of_triggers_is_named_and_only_concede_is_offered() {
        use verdigris_rule_engine::testing::{
            FOREST, GRIZZLY_BEARS, MockGame, P1, P2, SOUL_WARDEN,
        };

        use crate::EngineHost;

        let (game_engine, players) = MockGame::new([
            P1.battlefield([SOUL_WARDEN, SOUL_WARDEN, FOREST, FOREST]).hand([GRIZZLY_BEARS]),
            P2,
        ]);
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        game.host = EngineHost {
            game: game_engine,
            players,
        };
        game.starting_seat = 0;
        game.host.game.tick();
        let view = game.view(0);
        let cast = view
            .moves
            .iter()
            .find(|candidate| candidate.text.contains("Cast Grizzly Bears"))
            .expect("cast the Bears")
            .number;
        game.take(0, view.revision, &[cast], &[]).expect("casting is accepted");
        for seat in [0_u32, 1, 0] {
            let view = game.view(seat);
            if let Some(question) = &view.question {
                assert!(
                    question.text.contains("can't show this choice yet: order of triggers"),
                    "the question names the choice: {}",
                    question.text
                );
                assert_eq!(view.moves.len(), 1);
                assert_eq!(view.moves[0].kind, MoveKind::Concede);
                return;
            }
            let pass = view
                .moves
                .iter()
                .find(|candidate| candidate.kind == MoveKind::Pass)
                .expect("a pass move")
                .number;
            game.take(seat, view.revision, &[pass], &[]).expect("passing is accepted");
        }
        panic!("no order-of-triggers question reached: {:?}", game.view(0));
    }
}
