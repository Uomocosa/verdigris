use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Value;

use crate::cards;
use crate::datalog;
use crate::rules;

pub fn designation_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {
    if let Ok(found) = answers.entities.get(entity)
        && !found.contains::<cards::PhasedOut>()
        && let Some(held) = found.get::<cards::Designations>()
    {
        for designation in held.iter() {
            let vocabulary::terms::Designation(name) = *designation;
            let _ = facts.add(
                datalog::Solver::HAS_DESIGNATION,
                vec![Value::Entity(entity.to_bits()), Value::Sym(name)],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TOPAN_FREEBLADE;
    use crate::testing::TestResult;
    use crate::turns;
    use frogmyr::Facts;
    use frogmyr::Value;
    use vocabulary::RENOWNED;

    use super::designation_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TOPAN_FREEBLADE]), P2]);
        let [freeblade] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOPAN_FREEBLADE)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([freeblade]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            designation_facts(&answers.rules, &mut facts, *freeblade);
            assert!(facts.contains(
                &datalog::Solver::HAS_DESIGNATION,
                &[Value::Entity(freeblade.to_bits()), Value::Sym(*RENOWNED)]
            ));
        })
        .unwrap();
        Ok(())
    }
}
