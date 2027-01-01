use verdigris_rule_engine::{actions, turns};

use crate::{MagicMatch, MatchError};

pub fn submit(game: &mut MagicMatch, seat: u32, action: actions::Action) -> Result<(), MatchError> {
    let seat_index = usize::try_from(seat).unwrap_or(usize::MAX);
    let player = game.host.players.get(seat_index).copied().ok_or(MatchError::WrongSeat)?;
    let declared_step = match action {
        actions::Action::DeclareAttackers(_) => Some(turns::Step::DeclareAttackers),
        actions::Action::DeclareBlockers(_) => Some(turns::Step::DeclareBlockers),
        _ => game.declared_step,
    };
    if let Some(rejected) = game.host.submit(player, action) {
        return Err(game.refusal(rejected));
    }
    game.declared_step = declared_step;
    Ok(())
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::actions;

    use crate::{GameFormat, MagicMatch};

    use super::submit;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let early = actions::Action::DeclareAttackers(Vec::new());
        assert!(submit(&mut game, 0, early).is_err());
        assert_eq!(
            game.declared_step, None,
            "a refused declaration is not remembered"
        );
    }
}
