use crate::players;
use crate::rules;
use frogmyr::Facts;
use frogmyr::Value;

use crate::legality;

pub fn project_facts(answers: &rules::Rules, viewer: players::PlayerId) -> Facts {
    use crate::legality::DatalogLegality as L;

    let mut facts = Facts::default();
    for projector in L::PROJECTORS {
        (projector.run)(answers, viewer, &mut facts);
    }
    if bevy::log::tracing::enabled!(target: "verdigris::datalog::fallback", bevy::log::Level::DEBUG)
    {
        let (mut waived, mut added) = (Vec::new(), Vec::new());
        for (relation, tuple) in facts.iter() {
            let Some(Value::Sym(id)) = tuple.last() else {
                continue;
            };
            if relation == legality::DatalogLegality::WAIVED {
                waived.push(*id);
            } else if relation == legality::DatalogLegality::ADDED {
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
    use crate::events;
    use crate::legality;
    use crate::mana;
    use crate::players;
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

    use super::project_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([FOREST]).battlefield([GRIZZLY_BEARS]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.pass_priority()?;
        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        game.read_rules(|answers, _legal| {
            let facts = project_facts(answers, players::PlayerId(*p1));
            assert!(facts.contains(
                &legality::DatalogLegality::ZONE_NAME,
                &[
                    Value::Entity(battlefield.to_bits()),
                    Value::Sym("Battlefield")
                ]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::OBJECT,
                &[Value::Entity(forest.to_bits())]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::OPPONENT,
                &[
                    Value::Entity(players::PlayerId(*p1).to_bits()),
                    Value::Entity(players::PlayerId(*p2).to_bits()),
                ]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::CARD_TYPE,
                &[Value::Entity(forest.to_bits()), Value::Sym("Land")]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::PLAYER_FACT,
                &[Value::Entity(players::PlayerId(*p1).to_bits())]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::HAS,
                &[Value::Entity(bears.to_bits()), Value::Sym("creature")]
            ));
            assert!(!facts.contains(
                &legality::DatalogLegality::HAS,
                &[Value::Entity(forest.to_bits()), Value::Sym("creature")]
            ));
            assert!(facts.contains(
                &legality::DatalogLegality::YOU_CONTROL,
                &[Value::Entity(bears.to_bits())]
            ));
            assert!(!facts.contains(
                &legality::DatalogLegality::YOU_CONTROL,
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
            let facts = project_facts(answers, players::PlayerId(*p1));
            assert!(facts.contains(
                &legality::DatalogLegality::HAS,
                &[
                    Value::Entity(corpse_on_battlefield.to_bits()),
                    Value::Sym("summoning_sick"),
                ]
            ));
            for row in facts.matching(
                &legality::DatalogLegality::WAIVED,
                &[
                    Term::Var("E"),
                    Term::Var("C"),
                    Term::Var("P"),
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
