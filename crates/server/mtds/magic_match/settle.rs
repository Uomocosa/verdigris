use verdigris_rule_engine::actions;
use verdigris_rule_engine::turns;

use crate::{MagicMatch, MoveKind};

pub fn settle(game: &mut MagicMatch) {
    for _ in 0..200 {
        let board = game.host.snapshot(0);
        if board.is_game_over || board.pending_choice.is_some() {
            break;
        }
        if game.declared_step != Some(board.step) {
            game.declared_step = None;
        }
        if matches!(
            board.step,
            turns::Step::DeclareAttackers | turns::Step::DeclareBlockers
        ) && game.declared_step.is_none()
        {
            break;
        }
        let Some(priority) = board.priority_player else {
            let Some(active) =
                board.players.iter().position(|player| player.id == board.active_player)
            else {
                break;
            };
            if !game.auto_pass.get(active).copied().unwrap_or(false) {
                break;
            }
            let Some(active_player) = game.host.players.get(active).copied() else {
                break;
            };
            if game.host.submit(active_player, actions::Action::PassPriority).is_some() {
                break;
            }
            game.revision = game.revision.saturating_add(1);
            game.offered = [Vec::new(), Vec::new()];
            continue;
        };
        let Some(actor) = board.players.iter().position(|player| player.id == priority) else {
            break;
        };
        let actor_seat = u32::try_from(actor).unwrap_or(u32::MAX);
        if !game.auto_pass.get(actor).copied().unwrap_or(false) {
            break;
        }
        let stack_empty = board.stack.is_empty();
        let first_turn = (game.starting_seat == actor_seat && board.turn_number == 1)
            || (game.starting_seat != actor_seat && board.turn_number == 2);
        if first_turn
            && stack_empty
            && board.step == turns::Step::PrecombatMain
            && board.active_player == priority
        {
            break;
        }
        let (numbered, _) = game.offered_moves(actor_seat, &board);
        if numbered.is_empty()
            || numbered.iter().any(|candidate| {
                !matches!(
                    candidate.kind,
                    MoveKind::Pass | MoveKind::Concede | MoveKind::Mana
                )
            })
        {
            break;
        }
        let Some(seat_player) = game.host.players.get(actor).copied() else {
            break;
        };
        if game.host.submit(seat_player, actions::Action::PassPriority).is_some() {
            break;
        }
        game.revision = game.revision.saturating_add(1);
        game.offered = [Vec::new(), Vec::new()];
    }
}

#[cfg(test)]
mod tests {
    use crate::{CardSnapshot, GameFormat, MagicMatch, MoveKind};

    use super::settle;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        settle(&mut game);
        let seat = game.starting_seat;
        let view = game.view(seat);
        assert!(view.moves.iter().any(|candidate| candidate.kind == MoveKind::Pass));
    }

    #[test]
    fn auto_pass_never_passes_the_starting_seats_first_main_phase_on_an_empty_stack() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        for seed in 0..40_u64 {
            let mut game =
                MagicMatch::new(GameFormat::OneVsOne, &decks, seed).expect("a ready game");
            let board = game.host.snapshot(0);
            let starting = usize::try_from(game.starting_seat).expect("a seat");
            if board.players[starting].hand.iter().any(CardSnapshot::is_land) {
                continue;
            }
            let view = game.view(game.starting_seat);
            assert_eq!(
                view.turn_number, 1,
                "seed {seed} passed the first main phase"
            );
            assert_eq!(
                view.priority_seat,
                Some(game.starting_seat),
                "seed {seed} handed priority away in the first main phase"
            );
            return;
        }
        panic!("no seed in 0..40 deals the starting seat a hand without a land");
    }
}
