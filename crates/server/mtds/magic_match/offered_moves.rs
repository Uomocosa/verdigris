use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::rules;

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
    let push_move = |numbered: &mut Vec<NumberedMove>,
                     offered: &mut Vec<magic_match::OfferedMove>,
                     action: actions::Action,
                     text: String,
                     card: Option<u64>,
                     kind: MoveKind| {
        let number = u32::try_from(offered.len()).unwrap_or(u32::MAX);
        offered.push(magic_match::OfferedMove {
            number,
            seat,
            action,
        });
        numbered.push(NumberedMove {
            number,
            text,
            card,
            kind,
        });
    };
    let concede = |numbered: &mut Vec<NumberedMove>,
                   offered: &mut Vec<magic_match::OfferedMove>| {
        push_move(
            numbered,
            offered,
            actions::Action::Concede,
            "Concede".to_owned(),
            None,
            MoveKind::Concede,
        );
    };
    if board.pending_choice.is_some() {
        concede(&mut numbered, &mut offered);
        return (numbered, offered);
    }
    if board.priority_player != Some(player_entity) {
        concede(&mut numbered, &mut offered);
        return (numbered, offered);
    }
    let legal = game.host.game.read_rules(|_answers, legal| legal.clone()).unwrap_or_default();
    let mut has_pass = false;
    let mut has_concede = false;
    for (action, legality) in &legal.actions {
        if *legality != rules::Legality::Legal {
            continue;
        }
        match action {
            actions::Action::Play(card) => {
                let name = game.display_name(board, *card);
                push_move(
                    &mut numbered,
                    &mut offered,
                    action.clone(),
                    format!("Play {name}"),
                    Some(card.to_bits()),
                    MoveKind::Play,
                );
            }
            actions::Action::PassPriority => {
                has_pass = true;
            }
            actions::Action::Concede => {
                has_concede = true;
            }
            _ => {}
        }
    }
    for offer in game.mana_moves(board, seat) {
        push_move(
            &mut numbered,
            &mut offered,
            offer.action,
            offer.text,
            Some(offer.card),
            MoveKind::Mana,
        );
    }
    if has_pass || !board.is_game_over {
        push_move(
            &mut numbered,
            &mut offered,
            actions::Action::PassPriority,
            "Pass".to_owned(),
            None,
            MoveKind::Pass,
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
}
