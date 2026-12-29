use bevy::prelude::Entity;
use frogmyr::Rel;
use frogmyr::Term;
use frogmyr::Value;

use crate::actions;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;
use vocabulary::terms;

pub fn pick_candidates(
    answers: &datalog::Answers,
    pick: &actions::PickChoice,
    viewer: players::PlayerId,
) -> Result<Vec<(Entity, rules::Legality)>, datalog::TranslationError> {
    let check = match &pick.among {
        actions::Candidates::Fixed(_) => None,
        actions::Candidates::Checked { check, .. }
        | actions::Candidates::Matching { check, .. } => Some(check),
    };
    let players = answers.rules.players_in_game(rules::Players::All, None);
    let program = datalog::Solver::build_pick_program(&answers.rules, pick)?;
    let mut facts = datalog::Solver::project_facts_for_program(answers, viewer, &program)?;
    datalog::Solver::pick_candidate_facts(&answers.rules, &mut facts, pick);
    let derived = program.evaluate(&facts)?;
    let mut listed = Vec::new();
    for row in derived.matching(
        &Rel("pick_candidate"),
        &[
            Term::Val(Value::Sym(*pick.id)),
            Term::Var(datalog::Solver::X_VAR),
            Term::Var("S"),
        ],
    ) {
        let (Some(Value::Entity(candidate)), Some(Value::Entity(source))) =
            (row.get(1), row.get(2))
        else {
            continue;
        };
        let mut reasons: Vec<rules::Why> = Vec::new();
        if derived.contains(
            &datalog::Solver::VIOLATES,
            &[
                Value::Sym(*pick.id),
                Value::Entity(*candidate),
                Value::Entity(*source),
                Value::Sym("pick/not-matching"),
            ],
        ) {
            reasons.push(rules::Why::NotMatching);
        }
        if matches!(check, Some(actions::CandidateCheck::BecomeTarget)) {
            let target = if players.iter().any(|player| **player == Entity::from_bits(*candidate)) {
                terms::ObjectOrPlayer::Player(terms::PlayerId(Entity::from_bits(*candidate)))
            } else {
                terms::ObjectOrPlayer::Object(Entity::from_bits(*candidate))
            };
            reasons.extend(datalog::Solver::event_reasons(
                &answers.rules,
                &derived,
                *candidate,
                *source,
                &events::BecomeTarget {
                    target,
                    targeted_by: Entity::from_bits(*source),
                },
            ));
        } else if let Some(actions::CandidateCheck::Discard { cause, .. }) = check {
            reasons.extend(datalog::Solver::event_reasons(
                &answers.rules,
                &derived,
                *candidate,
                *source,
                &events::Discard {
                    cards: vec![Entity::from_bits(*candidate)],
                    cause: *cause,
                },
            ));
        } else if let Some(actions::CandidateCheck::Search(search)) = check {
            let found = vec![Entity::from_bits(*candidate)];
            let source_entity = pick.source.unwrap_or(Entity::PLACEHOLDER);
            reasons.extend(datalog::Solver::event_reasons(
                &answers.rules,
                &derived,
                *candidate,
                *source,
                &search.synthetic(pick.player, source_entity, found),
            ));
        } else if let Some(actions::CandidateCheck::Sacrifice { cause }) = check {
            reasons.extend(datalog::Solver::event_reasons(
                &answers.rules,
                &derived,
                *candidate,
                *source,
                &events::Sacrifice {
                    permanent: Entity::from_bits(*candidate),
                    cause: *cause,
                    player: pick.player,
                    source: pick.source.unwrap_or(Entity::PLACEHOLDER),
                },
            ));
        }
        let legality = if reasons.is_empty() {
            rules::Legality::Legal
        } else {
            rules::Legality::Illegal(reasons.clone())
        };
        listed.push((Entity::from_bits(*candidate), legality));
    }
    listed.sort_by_key(|(entity, _)| *entity);
    Ok(listed)
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use std::collections::BTreeSet;

    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::rules;
    use crate::testing::*;

    use super::pick_candidates;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let fixed = actions::PickChoice {
            id: actions::ChoiceId("701.9b/discard"),
            player: p1.id,
            source: None,
            among: actions::Candidates::Fixed(BTreeSet::from([*bears])),
            count: actions::Count::exactly(1),
            ordered: false,
        };
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                assert_eq!(
                    pick_candidates(&answers, &fixed, fixed.player),
                    Ok(vec![(*bears, rules::Legality::Legal)])
                );
            })
            .unwrap();
        Ok(())
    }
}
