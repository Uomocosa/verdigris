use std::collections::BTreeSet;

use frogmyr::Facts;
use frogmyr::Rel;

use crate::datalog;
use crate::players;
use crate::rules;

pub fn project_facts_for(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    needed: &BTreeSet<Rel>,
) -> Result<Facts, datalog::TranslationError> {
    use crate::datalog::Solver as L;

    let produced: BTreeSet<Rel> =
        L::PROJECTORS.iter().flat_map(|projector| projector.produces.iter().copied()).collect();
    for relation in needed {
        if !produced.contains(relation) {
            return Err(datalog::TranslationError::UnprojectedRelation(*relation));
        }
    }
    let mut facts = Facts::default();
    let modifications = rules::ModificationsCache::new(&answers.rules);
    let mut ran = Vec::new();
    let mut skipped = Vec::new();
    for projector in L::PROJECTORS {
        if projector.produces.iter().any(|relation| needed.contains(relation)) {
            (projector.run)(answers, viewer, &mut facts, &modifications);
            ran.push(projector.name);
        } else {
            skipped.push(projector.name);
        }
    }
    let projected = facts.iter().count();
    bevy::log::trace!(target: "verdigris::datalog::projection", needed = ?needed, ran = ?ran, skipped = ?skipped, facts = projected, "projected facts");
    Ok(facts)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::HAND;
    use crate::datalog;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use frogmyr::Rel;
    use frogmyr::Value;

    use super::project_facts_for;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let facts = project_facts_for(
                answers,
                players::PlayerId(*p1),
                &BTreeSet::from([datalog::Solver::CARD_TYPE]),
            )
            .unwrap();
            assert!(facts.contains(
                &datalog::Solver::CARD_TYPE,
                &[Value::Entity(forest.to_bits()), Value::Sym("Land")]
            ));
            let made_up = Rel("made_up_relation");
            assert_eq!(
                project_facts_for(answers, players::PlayerId(*p1), &BTreeSet::from([made_up]),),
                Err(datalog::TranslationError::UnprojectedRelation(made_up))
            );
        })
        .unwrap();
        Ok(())
    }
}
