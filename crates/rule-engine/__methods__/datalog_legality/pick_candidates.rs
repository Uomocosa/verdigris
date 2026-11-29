use bevy::prelude::Entity;
use frogmyr::Rel;
use frogmyr::Term;
use frogmyr::Value;

use crate::actions;
use crate::legality;
use crate::players;
use crate::rules;

pub fn pick_candidates(
    answers: &rules::Rules,
    pick: &actions::PickChoice,
    viewer: players::PlayerId,
) -> Result<Vec<(Entity, rules::Legality)>, legality::TranslationError> {
    let actions::Candidates::Matching { filter, check, .. } = &pick.among else {
        return Ok(pick.candidates(answers));
    };
    if *check != actions::CandidateCheck::None {
        return Ok(pick.candidates(answers));
    }
    let mut facts = legality::DatalogLegality::project_facts(answers, viewer);
    legality::DatalogLegality::pick_candidate_facts(answers, &mut facts, pick);
    let derived = legality::DatalogLegality::build_pick_program(filter)?.evaluate(&facts)?;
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
        let legality = if derived.contains(
            &legality::DatalogLegality::VIOLATES,
            &[
                Value::Sym(*pick.id),
                Value::Entity(*candidate),
                Value::Entity(*source),
                Value::Sym("pick/not-matching"),
            ],
        ) {
            rules::Legality::Illegal(vec![rules::Why::NotMatching])
        } else {
            rules::Legality::Legal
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
