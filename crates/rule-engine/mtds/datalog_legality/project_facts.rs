use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use frogmyr::Facts;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::legality;

pub fn project_facts(answers: &rules::Rules, viewer: players::PlayerId) -> Facts {
    let mut facts = Facts::default();
    let players_in_game = answers.players_in_game(rules::Players::All, Some(viewer));
    for player in &players_in_game {
        let _ = facts.add(
            legality::DatalogLegality::PLAYER_FACT,
            vec![Value::Entity(player.to_bits())],
        );
    }
    for first in &players_in_game {
        for second in &players_in_game {
            if first != second {
                let _ = facts.add(
                    legality::DatalogLegality::OPPONENT,
                    vec![
                        Value::Entity(first.to_bits()),
                        Value::Entity(second.to_bits()),
                    ],
                );
            }
        }
    }
    if let Some(ruleset) = answers.rulesets.iter().next() {
        for source in ruleset.cards.keys() {
            #[rustfmt::skip]
            let _ = facts.add(legality::DatalogLegality::SOURCE, vec![Value::Entity(*source)]);
        }
    }
    let visible = legality::DatalogLegality::visible_entities(answers, viewer);
    for entity in &visible {
        legality::DatalogLegality::entity_facts(answers, &mut facts, *entity);
        legality::DatalogLegality::has_facts(answers, &mut facts, *entity);
        legality::DatalogLegality::activation_facts(answers, &mut facts, *entity);
        let is_controlled_by_viewer = answers
            .entities
            .get(*entity)
            .ok()
            .and_then(|found| found.get::<cards::Controller>())
            .is_some_and(|controller| **controller == viewer);
        if is_controlled_by_viewer {
            let _ = facts.add(
                legality::DatalogLegality::YOU_CONTROL,
                vec![Value::Entity(entity.to_bits())],
            );
        }
    }
    legality::DatalogLegality::turn_facts(answers, &mut facts);
    legality::DatalogLegality::stack_facts(answers, &mut facts, &players_in_game);
    legality::DatalogLegality::history_facts(answers, viewer, &mut facts);
    for (entity, zone, _owner) in answers.zones.iter() {
        let _ = facts.add(
            legality::DatalogLegality::ZONE_NAME,
            vec![
                Value::Entity(entity.to_bits()),
                Value::Sym(legality::DatalogLegality::zone_name(*zone)),
            ],
        );
    }
    for entity in &visible {
        for player in &players_in_game {
            legality::DatalogLegality::pair_facts(answers, &mut facts, *entity, *player);
        }
    }
    for blocker in &visible {
        for attacker in &visible {
            let declare = events::DeclareBlocker {
                blocker: *blocker,
                attacker: *attacker,
                player: viewer,
            };
            legality::DatalogLegality::pair_facts_for(
                answers,
                &mut facts,
                &declare,
                *blocker,
                *attacker,
                *events::DeclareBlocker::ID,
                &rules::ArgRef::Arg(events::DeclareBlocker::BLOCKER),
                &rules::ArgRef::Arg(events::DeclareBlocker::ATTACKER),
            );
        }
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
