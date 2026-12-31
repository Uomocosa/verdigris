use verdigris_rule_engine::actions;

use crate::magic_match;
use crate::{MagicMatch, MatchError};

pub fn choice_action(
    game: &MagicMatch,
    kind: &str,
    amounts: &[u32],
    selected: &[magic_match::OfferedMove],
) -> Result<actions::Action, MatchError> {
    match kind {
        "damage" => {
            if amounts.len() != selected.len() {
                return Err(MatchError::WrongAmounts);
            }
            let mut assignments = Vec::new();
            let mut targets = Vec::new();
            for (candidate, amount) in selected.iter().zip(amounts.iter()) {
                let magic_match::PreparedMove::Damage { target, .. } = candidate.prepared else {
                    return Err(MatchError::ContradictoryMoves);
                };
                if targets.contains(&target) {
                    return Err(MatchError::ContradictoryMoves);
                }
                targets.push(target);
                assignments.push(actions::DamageAssignment {
                    target,
                    amount: *amount,
                });
            }
            Ok(actions::Action::AssignCombatDamage(assignments))
        }
        "pick" => {
            let mut picked = Vec::new();
            for candidate in selected {
                let magic_match::PreparedMove::Pick(entity) = candidate.prepared else {
                    return Err(MatchError::ContradictoryMoves);
                };
                picked.push(entity);
            }
            if let Some(actions::Choice::Pick(pick)) = game.host.game.pending_choice() {
                let count = u32::try_from(picked.len()).unwrap_or(u32::MAX);
                if count < pick.count.min || count > pick.count.max {
                    return Err(MatchError::Refused(format!(
                        "Choose between {} and {}",
                        pick.count.min, pick.count.max
                    )));
                }
            }
            Ok(actions::Action::Choose(picked))
        }
        "mode" => {
            let mut picked = Vec::new();
            for candidate in selected {
                let magic_match::PreparedMove::Mode(mode) = candidate.prepared else {
                    return Err(MatchError::ContradictoryMoves);
                };
                picked.push(mode);
            }
            if let Some(actions::Choice::Modes(mode_choice)) = game.host.game.pending_choice() {
                let count = u32::try_from(picked.len()).unwrap_or(u32::MAX);
                if count < mode_choice.count.min || count > mode_choice.count.max {
                    return Err(MatchError::Refused(format!(
                        "Choose between {} and {} modes",
                        mode_choice.count.min, mode_choice.count.max
                    )));
                }
            }
            Ok(actions::Action::ChooseModes(picked))
        }
        "number" => {
            let first = selected.first().ok_or(MatchError::NoMovesSelected)?;
            let magic_match::PreparedMove::Number(value) = first.prepared else {
                return Err(MatchError::ContradictoryMoves);
            };
            Ok(actions::Action::ChooseNumber(value))
        }
        _ => Err(MatchError::ContradictoryMoves),
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch};

    use super::choice_action;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        assert_eq!(
            choice_action(&game, "damage", &[1], &[]),
            Err(crate::MatchError::WrongAmounts)
        );
    }
}
