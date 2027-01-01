use verdigris_rule_engine::{actions, turns};

use crate::magic_match;
use crate::{MagicMatch, MatchError, MoveKind};

pub fn perform_selected(
    game: &mut MagicMatch,
    seat: u32,
    amounts: &[u32],
    selected: &[magic_match::OfferedMove],
) -> Result<(), MatchError> {
    let seat_index = usize::try_from(seat).unwrap_or(0);
    if seat_index >= game.host.players.len() {
        return Err(MatchError::WrongSeat);
    }
    if selected.is_empty() {
        if !amounts.is_empty() {
            return Err(MatchError::UnexpectedAmounts);
        }
        let stored = game.offered.get(seat_index).cloned().unwrap_or_default();
        let step = game.host.snapshot(seat_index).step;
        let undeclared = (game.declared_step != Some(step)).then_some(step);
        if stored.iter().any(|candidate| candidate.kind == MoveKind::Attacker)
            || undeclared == Some(turns::Step::DeclareAttackers)
        {
            game.submit(seat, actions::Action::DeclareAttackers(Vec::new()))?;
        } else if stored.iter().any(|candidate| matches!(candidate.kind, MoveKind::Blocker { .. }))
            || undeclared == Some(turns::Step::DeclareBlockers)
        {
            game.submit(seat, actions::Action::DeclareBlockers(Vec::new()))?;
        } else if let Some(choice) = game.host.game.pending_choice() {
            match choice {
                actions::Choice::Pick(pick) if pick.count.min == 0 => {
                    game.submit(seat, actions::Action::Choose(Vec::new()))?;
                }
                actions::Choice::Modes(mode_choice) if mode_choice.count.min == 0 => {
                    game.submit(seat, actions::Action::ChooseModes(Vec::new()))?;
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
            if let actions::Action::Cast { spell, form } = action {
                game.tap_for_cast(seat, spell, form)?;
            }
            game.submit(seat, action)?;
        }
        "attacker" => {
            let mut attackers = Vec::new();
            for candidate in selected {
                let magic_match::PreparedMove::Attacker(attacker) = candidate.prepared else {
                    return Err(MatchError::ContradictoryMoves);
                };
                attackers.push(attacker);
            }
            game.submit(seat, actions::Action::DeclareAttackers(attackers))?;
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
            game.submit(seat, actions::Action::DeclareBlockers(assignments))?;
        }
        "damage" | "pick" | "mode" | "number" => {
            let action = game.choice_action(first_kind, amounts, selected)?;
            game.submit(seat, action)?;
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

    #[test]
    fn a_refused_cast_does_not_make_the_next_one_look_refused() {
        use verdigris_rule_engine::testing::{HOLY_STRENGTH, ISLAND, P1, P2, TOME_SCOUR, TUNDRA};
        let mut game = MagicMatch::from_prepared(
            5,
            verdigris_rule_engine::turns::Step::PrecombatMain,
            [
                P1.battlefield([ISLAND, TUNDRA]).hand([TOME_SCOUR, HOLY_STRENGTH]),
                P2,
            ],
        );
        for (text, is_accepted) in [("Cast Holy Strength", false), ("Cast Tome Scour", true)] {
            let view = game.view(0);
            let cast = view.moves.iter().find(|made| made.text == text).expect(text).number;
            let result = game.take(0, view.revision, &[cast], &[]);
            assert_eq!(result.is_ok(), is_accepted, "{text}: {result:?}");
            assert!(
                game.view(0).revision > view.revision,
                "{text}: the pages hear about it, a refused cast also taps lands"
            );
        }
        assert!(
            game.view(0).question.is_some(),
            "Tome Scour asks its target"
        );
    }
}
