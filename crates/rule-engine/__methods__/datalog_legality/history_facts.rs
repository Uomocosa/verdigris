use std::collections::BTreeMap;

use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Rel;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality;
use crate::players;
use crate::rules;
use crate::zones;

pub fn history_facts(answers: &rules::Rules, viewer: players::PlayerId, facts: &mut Facts) {
    let Ok(history) = answers.history.single() else {
        return;
    };
    let visible = legality::DatalogLegality::visible_entities(answers, viewer);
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
        let _ = facts.add(
            legality::DatalogLegality::HAPPENED,
            vec![
                Value::Int(i64::from(row.turn)),
                Value::Int(i64::from(row.seq)),
                Value::Sym(row.event),
                Value::Sym(row.arg),
                row.value,
            ],
        );
        grouped.entry((row.turn, row.seq, row.event)).or_default().insert(row.arg, row.value);
    }
    for row in &history.was_rows {
        if !visible.contains(&current_of(row.entity)) {
            continue;
        }
        let _ = facts.add(
            legality::DatalogLegality::WAS,
            vec![
                Value::Int(i64::from(row.seq)),
                Value::Entity(row.entity),
                Value::Sym(row.characteristic),
                row.value,
            ],
        );
    }
    let views: [(&str, Rel, &[&str]); 5] = [
        (
            *events::Cast::ID,
            legality::DatalogLegality::DID_CAST,
            &[*events::Cast::SPELL, *events::Cast::CASTER],
        ),
        (
            *events::Play::ID,
            legality::DatalogLegality::DID_PLAY,
            &[*events::Play::CARD, *events::Play::PLAYER],
        ),
        (
            *events::Attack::ID,
            legality::DatalogLegality::DID_ATTACK,
            &[*events::Attack::ATTACKER],
        ),
        (
            *events::DeclareBlocker::ID,
            legality::DatalogLegality::DID_DECLARE_BLOCKER,
            &[
                *events::DeclareBlocker::BLOCKER,
                *events::DeclareBlocker::ATTACKER,
            ],
        ),
        (
            *events::PutIntoGraveyard::ID,
            legality::DatalogLegality::DID_PUT_INTO_GRAVEYARD,
            &[
                *events::PutIntoGraveyard::OBJECT,
                *events::PutIntoGraveyard::CAUSE,
            ],
        ),
    ];
    for ((turn, seq, event), argued) in &grouped {
        for (id, rel, arg_names) in views {
            if *event != id {
                continue;
            }
            let mut values = vec![Value::Int(i64::from(*turn)), Value::Int(i64::from(*seq))];
            for arg in arg_names {
                let Some(value) = argued.get(arg) else {
                    break;
                };
                values.push(*value);
            }
            if values.len() == arg_names.len().saturating_add(2) {
                let _ = facts.add(rel, values);
            }
        }
    }
    legality::DatalogLegality::burial_facts(answers, viewer, facts);
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::events;
    use crate::legality;
    use crate::mana;
    use crate::testing::FOREST;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::*;
    use crate::turns;
    use frogmyr::Facts;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::rules::traits::event::Event;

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
            history_facts(answers, p1.id, &mut facts);
            let happened = facts.matching(
                &legality::DatalogLegality::HAPPENED,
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
                &legality::DatalogLegality::DID_ATTACK,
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
            history_facts(answers, p1.id, &mut facts);
            let damage = facts.matching(
                &legality::DatalogLegality::HAPPENED,
                &[
                    Term::Val(Value::Int(1)),
                    Term::Var("S"),
                    Term::Val(Value::Sym(*events::DealDamage::ID)),
                    Term::Var("A"),
                    Term::Var("V"),
                ],
            );
            assert_eq!(damage.len(), 3);
            assert!(damage.iter().any(|row| row[4] == Value::Int(3)));
            let Value::Int(damage_seq) = damage[0][1] else {
                panic!();
            };
            let burials = facts.matching(
                &legality::DatalogLegality::DID_PUT_INTO_GRAVEYARD,
                &[
                    Term::Val(Value::Int(1)),
                    Term::Var("S"),
                    Term::Val(Value::Entity(bears.to_bits())),
                    Term::Var("C"),
                ],
            );
            assert_eq!(burials.len(), 1);
            let Value::Int(burial_seq) = burials[0][1] else {
                panic!();
            };
            assert!(damage_seq < burial_seq);
            let power = facts.matching(
                &legality::DatalogLegality::WAS,
                &[
                    Term::Val(Value::Int(burial_seq)),
                    Term::Val(Value::Entity(bears.to_bits())),
                    Term::Val(Value::Sym("Power")),
                    Term::Val(Value::Int(2)),
                ],
            );
            assert_eq!(power.len(), 1);
            let toughness = facts.matching(
                &legality::DatalogLegality::WAS,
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
                history_facts(answers, viewer, &mut facts);
                let attacks = facts.matching(
                    &legality::DatalogLegality::DID_ATTACK,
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
                    &legality::DatalogLegality::HAPPENED,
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
                    &legality::DatalogLegality::WAS,
                    &[
                        Term::Var("S"),
                        Term::Var("E"),
                        Term::Var("C"),
                        Term::Var("V"),
                    ],
                ) {
                    assert!(!row.contains(&Value::Entity(forest.to_bits())));
                }
                let power = facts.matching(
                    &legality::DatalogLegality::WAS,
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
