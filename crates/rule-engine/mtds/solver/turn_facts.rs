use crate::rules;
use frogmyr::Facts;
use frogmyr::Value;

use crate::datalog;

pub fn turn_facts(answers: &rules::Rules, facts: &mut Facts) {
    if let Ok(state) = answers.state.single() {
        if let Some(holder) = state.priority.holder {
            let _ = facts.add(datalog::PRIORITY, vec![Value::Entity(holder.to_bits())]);
        }
        let _ = facts.add(
            datalog::ACTIVE,
            vec![Value::Entity(state.turn.active.to_bits())],
        );
        let _ = facts.add(
            datalog::Solver::TURN_NUMBER,
            vec![Value::Int(i64::from(state.turn.number))],
        );
        let _ = facts.add(
            datalog::STEP,
            vec![Value::Sym(datalog::Solver::step_symbol(state.turn.step))],
        );
    }
    let _ = facts.add(datalog::MAIN_STEP, vec![Value::Sym("PrecombatMain")]);
    let _ = facts.add(datalog::MAIN_STEP, vec![Value::Sym("PostcombatMain")]);
}

#[cfg(test)]
mod tests {
    use crate::datalog;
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
            turn_facts(&answers.rules, &mut facts);
            assert!(facts.contains(&datalog::MAIN_STEP, &[Value::Sym("PrecombatMain")]));
            assert!(facts.contains(&datalog::STEP, &[Value::Sym("PrecombatMain")]));
            assert!(facts.contains(
                &datalog::ACTIVE,
                &[Value::Entity(players::PlayerId(*p1).to_bits())]
            ));
            assert!(facts.contains(&datalog::Solver::TURN_NUMBER, &[Value::Int(1)]));
            assert!(facts.contains(
                &datalog::PRIORITY,
                &[Value::Entity(players::PlayerId(*p2).to_bits())]
            ));
        })
        .unwrap();
        Ok(())
    }
}
