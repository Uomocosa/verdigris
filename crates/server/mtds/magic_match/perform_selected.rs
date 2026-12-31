use verdigris_rule_engine::actions;

use crate::magic_match;
use crate::{MagicMatch, MatchError, MoveKind};

pub fn perform_selected(
    game: &mut MagicMatch,
    seat: u32,
    amounts: &[u32],
    selected: &[magic_match::OfferedMove],
) -> Result<(), MatchError> {
    let seat_index = usize::try_from(seat).unwrap_or(0);
    let seat_player = game.host.players.get(seat_index).copied().ok_or(MatchError::WrongSeat)?;
    let submit = |game: &mut MagicMatch, action: actions::Action| -> Result<(), MatchError> {
        game.host.submit(seat_player, action).map_or(Ok(()), |rejected| Err(game.refusal(rejected)))
    };
    if selected.is_empty() {
        if !amounts.is_empty() {
            return Err(MatchError::UnexpectedAmounts);
        }
        let stored = game.offered.get(seat_index).cloned().unwrap_or_default();
        let declare_step = game.host.snapshot(seat_index).step;
        if stored.iter().any(|candidate| candidate.kind == MoveKind::Attacker)
            || declare_step == verdigris_rule_engine::turns::Step::DeclareAttackers
        {
            submit(game, actions::Action::DeclareAttackers(Vec::new()))?;
        } else if stored.iter().any(|candidate| matches!(candidate.kind, MoveKind::Blocker { .. }))
            || declare_step == verdigris_rule_engine::turns::Step::DeclareBlockers
        {
            submit(game, actions::Action::DeclareBlockers(Vec::new()))?;
        } else if let Some(choice) = game.host.game.pending_choice() {
            match choice {
                actions::Choice::Pick(pick) if pick.count.min == 0 => {
                    submit(game, actions::Action::Choose(Vec::new()))?;
                }
                actions::Choice::Modes(mode_choice) if mode_choice.count.min == 0 => {
                    submit(game, actions::Action::ChooseModes(Vec::new()))?;
                }
                _ => return Err(MatchError::NoMovesSelected),
            }
        } else {
            return Err(MatchError::NoMovesSelected);
        }
        return Ok(());
    }
    let category = |prepared: &magic_match::PreparedMove| match prepared {
        magic_match::PreparedMove::Action(actions::Action::Cast { .. }) => "cast",
        magic_match::PreparedMove::Action(_) => "action",
        magic_match::PreparedMove::Attacker(_) => "attacker",
        magic_match::PreparedMove::Blocker(_) => "blocker",
        magic_match::PreparedMove::Damage { .. } => "damage",
        magic_match::PreparedMove::Pick(_) => "pick",
        magic_match::PreparedMove::Mode(_) => "mode",
        magic_match::PreparedMove::Number(_) => "number",
    };
    let first = selected.first().ok_or(MatchError::NoMovesSelected)?;
    let first_kind = category(&first.prepared);
    if selected.iter().any(|candidate| category(&candidate.prepared) != first_kind) {
        return Err(MatchError::ContradictoryMoves);
    }
    if first_kind != "damage" && !amounts.is_empty() {
        return Err(MatchError::UnexpectedAmounts);
    }
    match first_kind {
        "action" | "cast" => {
            if selected.len() != 1 {
                return Err(MatchError::ContradictoryMoves);
            }
            let magic_match::PreparedMove::Action(action) = first.prepared.clone() else {
                return Err(MatchError::ContradictoryMoves);
            };
            if let actions::Action::Cast { spell, .. } = action {
                game.tap_for_cast(seat, spell)?;
            }
            submit(game, action)?;
        }
        "attacker" => {
            let mut attackers = Vec::new();
            for candidate in selected {
                let magic_match::PreparedMove::Attacker(attacker) = candidate.prepared else {
                    return Err(MatchError::ContradictoryMoves);
                };
                attackers.push(attacker);
            }
            submit(game, actions::Action::DeclareAttackers(attackers))?;
        }
        "blocker" => {
            let mut assignments = Vec::new();
            let mut blockers = Vec::new();
            for candidate in selected {
                let magic_match::PreparedMove::Blocker(assignment) = candidate.prepared else {
                    return Err(MatchError::ContradictoryMoves);
                };
                if blockers.contains(&assignment.blocker) {
                    return Err(MatchError::ContradictoryMoves);
                }
                blockers.push(assignment.blocker);
                assignments.push(assignment);
            }
            submit(game, actions::Action::DeclareBlockers(assignments))?;
        }
        "damage" | "pick" | "mode" | "number" => {
            let action = game.choice_action(first_kind, amounts, selected)?;
            submit(game, action)?;
        }
        _ => return Err(MatchError::ContradictoryMoves),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch};

    use super::perform_selected;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        assert_eq!(
            perform_selected(&mut game, 9, &[], &[]),
            Err(crate::MatchError::WrongSeat)
        );
    }
}
