use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Value;

use crate::counters;
use crate::legality;
use crate::rules;

pub fn counter_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {
    let Some(held) =
        answers.entities.get(entity).ok().and_then(|found| found.get::<counters::Counters>())
    else {
        return;
    };
    for (kind, count) in held.iter() {
        let _ = facts.add(
            legality::DatalogLegality::COUNTERS,
            vec![
                Value::Entity(entity.to_bits()),
                Value::Sym(**kind),
                Value::Int(i64::from(*count)),
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::legality;
    use crate::mana;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::SPIKE_FEEDER;
    use crate::testing::TestResult;
    use frogmyr::Facts;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::counter_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([SPIKE_FEEDER]).mana_pool(mana![1, G, G]), P2]);
        let [feeder] = game.player(p1).cards_in(HAND).exactly::<1>(SPIKE_FEEDER)?;
        game.play([p1.cast(feeder).pass_priority(), p2.pass_priority()])?;
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPIKE_FEEDER)?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            counter_facts(answers, &mut facts, *entered);
            assert!(facts.contains(
                &legality::DatalogLegality::COUNTERS,
                &[
                    Value::Entity(entered.to_bits()),
                    Value::Sym(*PLUS_ONE_PLUS_ONE),
                    Value::Int(2),
                ]
            ));
            let mut no_facts = Facts::default();
            counter_facts(answers, &mut no_facts, *p2);
            assert_eq!(
                no_facts.matching(
                    &legality::DatalogLegality::COUNTERS,
                    &[
                        Term::Val(Value::Entity((*p2).to_bits())),
                        Term::Var("K"),
                        Term::Var("N")
                    ]
                ),
                Vec::<&Vec<Value>>::new()
            );
        })
        .unwrap();
        Ok(())
    }
}
