use crate::rules;
use crate::turns;
use frogmyr::Facts;
use frogmyr::Value;

use crate::legality;

pub fn turn_facts(answers: &rules::Rules, facts: &mut Facts) {
    let step_name = |step: turns::Step| match step {
        turns::Step::Untap => "Untap",
        turns::Step::Upkeep => "Upkeep",
        turns::Step::Draw => "Draw",
        turns::Step::PrecombatMain => "PrecombatMain",
        turns::Step::BeginningOfCombat => "BeginningOfCombat",
        turns::Step::DeclareAttackers => "DeclareAttackers",
        turns::Step::DeclareBlockers => "DeclareBlockers",
        turns::Step::CombatDamage => "CombatDamage",
        turns::Step::SecondCombatDamage => "SecondCombatDamage",
        turns::Step::EndOfCombat => "EndOfCombat",
        turns::Step::PostcombatMain => "PostcombatMain",
        turns::Step::End => "End",
        turns::Step::Cleanup => "Cleanup",
    };
    if let Ok(state) = answers.state.single() {
        if let Some(holder) = state.priority.holder {
            let _ = facts.add(
                legality::DatalogLegality::PRIORITY,
                vec![Value::Entity(holder.to_bits())],
            );
        }
        let _ = facts.add(
            legality::DatalogLegality::ACTIVE,
            vec![Value::Entity(state.turn.active.to_bits())],
        );
        let _ = facts.add(
            legality::DatalogLegality::TURN_NUMBER,
            vec![Value::Int(i64::from(state.turn.number))],
        );
        let _ = facts.add(
            legality::DatalogLegality::STEP,
            vec![Value::Sym(step_name(state.turn.step))],
        );
    }
    let _ = facts.add(
        legality::DatalogLegality::MAIN_STEP,
        vec![Value::Sym("PrecombatMain")],
    );
    let _ = facts.add(
        legality::DatalogLegality::MAIN_STEP,
        vec![Value::Sym("PostcombatMain")],
    );
}

#[cfg(test)]
mod tests {
    use crate::legality;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use frogmyr::Facts;
    use frogmyr::Value;

    use super::turn_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            turn_facts(answers, &mut facts);
            assert!(facts.contains(
                &legality::DatalogLegality::MAIN_STEP,
                &[Value::Sym("PrecombatMain")]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::STEP,
                &[Value::Sym("PrecombatMain")]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::ACTIVE,
                &[Value::Entity(players::PlayerId(*p1).to_bits())]
            ));
            assert!(facts.contains(&legality::DatalogLegality::TURN_NUMBER, &[Value::Int(1)]));
            assert!(facts.contains(
                &legality::DatalogLegality::PRIORITY,
                &[Value::Entity(players::PlayerId(*p2).to_bits())]
            ));
        })
        .unwrap();
        Ok(())
    }
}
