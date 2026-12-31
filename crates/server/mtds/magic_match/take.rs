use verdigris_rule_engine::actions;

use crate::{MagicMatch, MatchError};

pub fn take(
    game: &mut MagicMatch,
    seat: u32,
    revision: u64,
    moves: &[u32],
    amounts: &[u32],
) -> Result<(), MatchError> {
    if seat > 1 {
        return Err(MatchError::WrongSeat);
    }
    if revision != game.revision {
        return Err(MatchError::StaleRevision);
    }
    if moves.is_empty() {
        return Err(MatchError::NoMovesSelected);
    }
    if moves.len() > 1 {
        return Err(MatchError::ContradictoryMoves);
    }
    if !amounts.is_empty() {
        return Err(MatchError::UnexpectedAmounts);
    }
    let seat_index = usize::try_from(seat).unwrap_or(0);
    let wanted = *moves.first().ok_or(MatchError::NoMovesSelected)?;
    let offered = game
        .offered
        .get(seat_index)
        .ok_or(MatchError::WrongSeat)?
        .iter()
        .find(|candidate| candidate.number == wanted)
        .ok_or(MatchError::UnknownMove)?
        .clone();
    if offered.seat != seat {
        return Err(MatchError::NotYourMove);
    }
    let seat_player = game.host.players.get(seat_index).copied().ok_or(MatchError::WrongSeat)?;
    if let Some(rejected) = game.host.submit(seat_player, offered.action) {
        return Err(MatchError::Refused(match rejected {
            actions::Rejected::CannotPay { .. } => "You cannot pay that cost yet".to_owned(),
            actions::Rejected::NoPriority { .. } => "You do not have priority".to_owned(),
            actions::Rejected::NothingToChoose { .. } => "There is nothing to choose".to_owned(),
            actions::Rejected::CannotCast { .. } | actions::Rejected::CannotPlay { .. } => {
                "That cannot be played now".to_owned()
            }
            actions::Rejected::CannotActivateManaAbility { .. } => {
                "That mana cannot be made now".to_owned()
            }
            actions::Rejected::CannotActivateAbility { .. } => {
                "That ability cannot be activated now".to_owned()
            }
            other => format!("The game refused that move: {other:?}"),
        }));
    }
    game.revision = game.revision.saturating_add(1);
    game.offered = [Vec::new(), Vec::new()];
    game.settle();
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch, MoveKind};

    use super::take;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let seat = game.starting_seat;
        let view = game.view(seat);
        let pass = view
            .moves
            .iter()
            .find(|candidate| candidate.kind == MoveKind::Pass)
            .expect("a pass move")
            .number;
        assert_eq!(
            take(&mut game, seat, view.revision + 1, &[pass], &[]),
            Err(crate::MatchError::StaleRevision),
            "a view made for another revision is refused"
        );
        assert_eq!(
            take(&mut game, seat, view.revision, &[900], &[]),
            Err(crate::MatchError::UnknownMove)
        );
        assert_eq!(
            take(&mut game, seat, view.revision, &[pass, pass], &[]),
            Err(crate::MatchError::ContradictoryMoves)
        );
        take(&mut game, seat, view.revision, &[pass], &[]).expect("passing is accepted");
        assert!(game.view(seat).revision > view.revision);
    }

    #[test]
    fn conceding_from_the_seat_that_is_not_asked_ends_the_game() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let other = 1 - game.starting_seat;
        let view = game.view(other);
        assert_eq!(view.moves.len(), 1);
        let concede = view.moves[0].number;
        take(&mut game, other, view.revision, &[concede], &[]).expect("conceding is accepted");
        let after = game.view(other);
        assert!(after.is_game_over, "the game ended: {after:?}");
        assert_eq!(after.winner_seat, Some(game.starting_seat));
    }
}
