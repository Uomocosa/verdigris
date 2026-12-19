use std::collections::BTreeMap;

use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Value;

use crate::datalog;
use crate::history;
use crate::players;
use crate::rules;
use crate::zones;

pub fn history_facts(answers: &rules::Rules, viewer: players::PlayerId, facts: &mut Facts) {
    let Ok(history) = answers.history.single() else {
        return;
    };
    let visible = datalog::Solver::visible_entities(answers, viewer);
    let in_game = answers.players_in_game(rules::Players::All, Some(viewer));
    let current_of = |bits: u64| -> Entity {
        let mut entity = Entity::from_bits(bits);
        while let Ok(found) = answers.entities.get(entity) {
            let Some(left) = found.get::<zones::LeftZone>().copied() else {
                break;
            };
            entity = *left;
        }
        entity
    };
    let mut grouped: BTreeMap<(u32, u32, &str), BTreeMap<&str, Value>> = BTreeMap::new();
    for row in &history.happened_rows {
        if let Value::Entity(bits) = row.value {
            let known = in_game.iter().any(|player| player.to_bits() == bits);
            if !known && !visible.contains(&current_of(bits)) {
                continue;
            }
        }
        let values: Vec<Value> = match row.value {
            Value::Entity(bits) => history::RecordedEvent::objects_at_event(
                answers,
                history,
                rules::EventId(row.event),
                row.seq,
                Entity::from_bits(bits),
            )
            .iter()
            .map(|entity| Value::Entity(entity.to_bits()))
            .collect(),
            value => vec![value],
        };
        for value in values {
            let _ = facts.add(
                datalog::Solver::HAPPENED,
                vec![
                    Value::Int(i64::from(row.turn)),
                    Value::Int(i64::from(row.seq)),
                    Value::Sym(row.event),
                    Value::Sym(row.arg),
                    value,
                ],
            );
        }
        grouped.entry((row.turn, row.seq, row.event)).or_default().insert(row.arg, row.value);
    }
    for row in &history.was_rows {
        if !visible.contains(&current_of(row.entity)) {
            continue;
        }
        let _ = facts.add(
            datalog::Solver::WAS,
            vec![
                Value::Int(i64::from(row.seq)),
                Value::Entity(row.entity),
                Value::Sym(row.characteristic),
                row.value,
            ],
        );
    }
    datalog::Solver::history_views(&grouped, facts);
    datalog::Solver::burial_facts(answers, viewer, facts);
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::datalog;
    use crate::events;
    use crate::mana;
    use crate::testing::FOREST;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::*;
    use crate::turns;
    use frogmyr::Facts;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use super::history_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        assert!(game.is_attacking(bears));
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            history_facts(&answers.rules, p1.id, &mut facts);
            let happened = facts.matching(
                &datalog::Solver::HAPPENED,
                &[
                    Term::Val(Value::Int(1)),
                    Term::Var("S"),
                    Term::Val(Value::Sym(*events::Attack::ID)),
                    Term::Val(Value::Sym(*events::Attack::ATTACKER)),
                    Term::Var("V"),
                ],
            );
            assert_eq!(happened.len(), 1);
            let attacks = facts.matching(
                &datalog::Solver::DID_ATTACK,
                &[
                    Term::Val(Value::Int(1)),
                    Term::Var("S"),
                    Term::Val(Value::Entity(bears.to_bits())),
                ],
            );
            assert_eq!(attacks.len(), 1);
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn activation_history_is_a_did_activate_view() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([DISOWNED_ANCESTOR]).mana_pool(mana![1, B]),
            P2,
        ]);
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
        game.play([p1.activate_ability(ancestor.activated_ability())])?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            history_facts(&answers.rules, p1.id, &mut facts);
            let activations = facts.matching(
                &datalog::Solver::DID_ACTIVATE,
                &[
                    Term::Val(Value::Int(1)),
                    Term::Var("S"),
                    Term::Val(Value::Entity(ancestor.to_bits())),
                    Term::Val(Value::Entity(p1.id.to_bits())),
                    Term::Val(Value::Int(0)),
                ],
            );
            assert_eq!(activations.len(), 1);
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn damage_before_graveyard_orders_history_and_keeps_last_known_power() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(bears).end_turn(), p2.end_turn()])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            history_facts(&answers.rules, p1.id, &mut facts);
            let damage = facts.matching(
                &datalog::Solver::HAPPENED,
                &[
                    Term::Val(Value::Int(1)),
                    Term::Var("S"),
                    Term::Val(Value::Sym(*events::DealDamage::ID)),
                    Term::Var("A"),
                    Term::Var("V"),
                ],
            );
            assert_eq!(damage.len(), 4);
            assert!(damage.iter().any(|row| row[4] == Value::Int(3)));
            let Value::Int(damage_seq) = damage[0][1] else {
                panic!();
            };
            let burials = facts.matching(
                &datalog::Solver::DID_PUT_INTO_GRAVEYARD,
                &[
                    Term::Val(Value::Int(1)),
                    Term::Var("S"),
                    Term::Val(Value::Entity(bears.to_bits())),
                    Term::Var(datalog::Solver::X_VAR),
                ],
            );
            assert_eq!(burials.len(), 1);
            let Value::Int(burial_seq) = burials[0][1] else {
                panic!();
            };
            assert!(damage_seq < burial_seq);
            let power = facts.matching(
                &datalog::Solver::WAS,
                &[
                    Term::Val(Value::Int(burial_seq)),
                    Term::Val(Value::Entity(bears.to_bits())),
                    Term::Val(Value::Sym("Power")),
                    Term::Val(Value::Int(2)),
                ],
            );
            assert_eq!(power.len(), 1);
            let toughness = facts.matching(
                &datalog::Solver::WAS,
                &[
                    Term::Val(Value::Int(burial_seq)),
                    Term::Val(Value::Entity(bears.to_bits())),
                    Term::Val(Value::Sym("Toughness")),
                    Term::Val(Value::Int(2)),
                ],
            );
            assert_eq!(toughness.len(), 1);
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn history_hides_cards_outside_the_viewers_view() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS]).hand([FOREST]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        for viewer in [p1.id, p2.id] {
            game.read_rules(|answers, _legal| {
                let mut facts = Facts::default();
                history_facts(&answers.rules, viewer, &mut facts);
                let attacks = facts.matching(
                    &datalog::Solver::DID_ATTACK,
                    &[
                        Term::Val(Value::Int(1)),
                        Term::Var("S"),
                        Term::Val(Value::Entity(bears.to_bits())),
                    ],
                );
                assert_eq!(attacks.len(), 1);
                let Value::Int(attack_seq) = attacks[0][1] else {
                    panic!();
                };
                for row in facts.matching(
                    &datalog::Solver::HAPPENED,
                    &[
                        Term::Var("T"),
                        Term::Var("S"),
                        Term::Var("E"),
                        Term::Var("A"),
                        Term::Var("V"),
                    ],
                ) {
                    assert!(!row.contains(&Value::Entity(forest.to_bits())));
                }
                for row in facts.matching(
                    &datalog::Solver::WAS,
                    &[
                        Term::Var("S"),
                        Term::Var("E"),
                        Term::Var(datalog::Solver::X_VAR),
                        Term::Var("V"),
                    ],
                ) {
                    assert!(!row.contains(&Value::Entity(forest.to_bits())));
                }
                let power = facts.matching(
                    &datalog::Solver::WAS,
                    &[
                        Term::Val(Value::Int(attack_seq)),
                        Term::Val(Value::Entity(bears.to_bits())),
                        Term::Val(Value::Sym("Power")),
                        Term::Val(Value::Int(2)),
                    ],
                );
                assert_eq!(power.len(), 1);
            })
            .unwrap();
        }
        Ok(())
    }
}
