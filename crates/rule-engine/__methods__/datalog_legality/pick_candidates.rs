use bevy::prelude::Entity;
use frogmyr::Rel;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::actions;
use crate::events;
use crate::legality;
use crate::players;
use crate::rules;

pub fn pick_candidates(
    answers: &rules::Rules,
    pick: &actions::PickChoice,
    viewer: players::PlayerId,
) -> Result<Vec<(Entity, rules::Legality)>, legality::TranslationError> {
    let check = match &pick.among {
        actions::Candidates::Fixed(_) => None,
        actions::Candidates::Matching { check, .. } => Some(check),
    };
    let mut facts = legality::DatalogLegality::project_facts(answers, viewer);
    legality::DatalogLegality::pick_candidate_facts(answers, &mut facts, pick);
    let derived = legality::DatalogLegality::build_pick_program(answers, pick)?.evaluate(&facts)?;
    let mut listed = Vec::new();
    for row in derived.matching(
        &Rel("pick_candidate"),
        &[
            Term::Val(Value::Sym(*pick.id)),
            Term::Var("C"),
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
            &legality::DatalogLegality::VIOLATES,
            &[
                Value::Sym(*pick.id),
                Value::Entity(*candidate),
                Value::Entity(*source),
                Value::Sym("pick/not-matching"),
            ],
        ) {
            reasons.push(rules::Why::NotMatching);
        }
        let violated = |event: &'static str, id: rules::RestrictionId| {
            derived.contains(
                &legality::DatalogLegality::VIOLATES,
                &[
                    Value::Sym(event),
                    Value::Entity(*candidate),
                    Value::Entity(*source),
                    Value::Sym(*id),
                ],
            )
        };
        if matches!(check, Some(actions::CandidateCheck::BecomeTarget)) {
            let event = events::BecomeTarget {
                target: Entity::from_bits(*candidate),
                spell_or_ability: Entity::from_bits(*source),
            };
            for change in legality::DatalogLegality::holder_changes(
                answers,
                &event,
                rules::Target::event::<events::BecomeTarget>(),
            ) {
                if let rules::Change::Restrict { restriction, .. } = change
                    && violated(*events::BecomeTarget::ID, restriction.id)
                {
                    reasons.push(rules::Why::Restriction(restriction.id));
                }
            }
            if !answers.performs(&event) {
                reasons.push(rules::Why::NotPerformable);
            }
        } else if let Some(actions::CandidateCheck::Discard { cause }) = check {
            let event = events::Discard {
                cards: vec![Entity::from_bits(*candidate)],
                cause: *cause,
            };
            for change in legality::DatalogLegality::holder_changes(
                answers,
                &event,
                rules::Target::event::<events::Discard>(),
            ) {
                if let rules::Change::Restrict { restriction, .. } = change
                    && violated(*events::Discard::ID, restriction.id)
                {
                    reasons.push(rules::Why::Restriction(restriction.id));
                }
            }
            if !answers.performs(&event) {
                reasons.push(rules::Why::NotPerformable);
            }
        }
        let legality = if reasons.is_empty() {
            rules::Legality::Legal
        } else {
            rules::Legality::Illegal(reasons)
        };
        listed.push((Entity::from_bits(*candidate), legality));
    }
    listed.sort_by_key(|(entity, _)| *entity);
    Ok(listed)
}

#[cfg(test)]
mod tests {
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
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    pick_candidates(&answers, &fixed, fixed.player),
                    Ok(vec![(*bears, rules::Legality::Legal)])
                );
            })
            .unwrap();
        Ok(())
    }
}
