use crate::players;
use frogmyr::Facts;
use frogmyr::Value;

use crate::datalog;
use crate::rules;

pub fn project_facts_with(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    modifications: &rules::ModificationsCache<'_, '_, '_>,
) -> Facts {
    use crate::datalog::Solver as L;

    let mut facts = Facts::default();
    for projector in L::PROJECTORS {
        (projector.run)(answers, viewer, &mut facts, modifications);
    }
    if bevy::log::tracing::enabled!(target: "verdigris::datalog::fallback", bevy::log::Level::DEBUG)
    {
        let (mut waived, mut added) = (Vec::new(), Vec::new());
        for (relation, tuple) in facts.iter() {
            let Some(Value::Sym(id)) = tuple.last() else {
                continue;
            };
            if relation == datalog::Solver::WAIVED {
                waived.push(*id);
            } else if relation == datalog::Solver::ADDED {
                added.push(*id);
            }
        }
        if !waived.is_empty() || !added.is_empty() {
            bevy::log::debug!(target: "verdigris::datalog::fallback", waived = waived.len(), added = added.len(), ?waived, ?added, "Datalog legality fell back to the Rust evaluator");
        }
    }
    facts
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::datalog;
    use crate::events;
    use crate::mana;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::testing::WALKING_CORPSE;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([FOREST]).battlefield([GRIZZLY_BEARS]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.pass_priority()?;
        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        game.read_rules(|answers, _legal| {
            let modifications = rules::ModificationsCache::new(&answers.rules);
            let facts = datalog::Solver::project_facts_with(
                answers,
                players::PlayerId(*p1),
                &modifications,
            );
            assert!(facts.contains(
                &datalog::Solver::ZONE_NAME,
                &[
                    Value::Entity(battlefield.to_bits()),
                    Value::Sym("Battlefield")
                ]
            ));
            assert!(facts.contains(&datalog::Solver::OBJECT, &[Value::Entity(forest.to_bits())]));
            assert!(facts.contains(
                &datalog::Solver::OPPONENT,
                &[
                    Value::Entity(players::PlayerId(*p1).to_bits()),
                    Value::Entity(players::PlayerId(*p2).to_bits()),
                ]
            ));
            assert!(facts.contains(
                &datalog::Solver::CARD_TYPE,
                &[Value::Entity(forest.to_bits()), Value::Sym("Land")]
            ));
            assert!(facts.contains(
                &datalog::Solver::PLAYER_FACT,
                &[Value::Entity(players::PlayerId(*p1).to_bits())]
            ));
            assert!(facts.contains(
                &datalog::Solver::HAS,
                &[Value::Entity(bears.to_bits()), Value::Sym("creature")]
            ));
            assert!(!facts.contains(
                &datalog::Solver::HAS,
                &[Value::Entity(forest.to_bits()), Value::Sym("creature")]
            ));
            assert!(facts.contains(
                &datalog::Solver::YOU_CONTROL,
                &[Value::Entity(bears.to_bits())]
            ));
            assert!(!facts.contains(
                &datalog::Solver::YOU_CONTROL,
                &[Value::Entity(forest.to_bits())]
            ));
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn projection_carries_has_facts_and_new_event_ids() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([WALKING_CORPSE]).mana_pool(mana![1, B]), P2]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()]).unwrap();
        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE).unwrap();
        game.read_rules(|answers, _legal| {
            let facts = datalog::Solver::project_facts(answers, players::PlayerId(*p1));
            assert!(facts.contains(
                &datalog::Solver::HAS,
                &[
                    Value::Entity(corpse_on_battlefield.to_bits()),
                    Value::Sym("summoning_sick"),
                ]
            ));
            for row in facts.matching(
                &datalog::Solver::WAIVED,
                &[
                    Term::Var("E"),
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::Y_VAR),
                    Term::Var("I"),
                ],
            ) {
                assert!(
                    row[0] == Value::Sym(*events::Play::ID)
                        || row[0] == Value::Sym(*events::Cast::ID)
                        || row[0] == Value::Sym(*events::Attack::ID)
                        || row[0] == Value::Sym(*events::DeclareBlocker::ID)
                );
            }
        })
        .unwrap();
    }
}
