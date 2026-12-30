use std::collections::BTreeMap;

use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Value;
use magic_vocabulary::logic::event::Event;

use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

pub fn burial_facts(answers: &rules::Rules, viewer: players::PlayerId, facts: &mut Facts) {
    let Ok(history) = answers.history.single() else {
        return;
    };
    let visible = datalog::Solver::visible_entities(answers, viewer);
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
    let mut moved: BTreeMap<(u32, u32), (Option<Entity>, Option<Value>)> = BTreeMap::new();
    for row in &history.happened_rows {
        if row.event != *events::MoveToZone::ID {
            continue;
        }
        let (to, cause) = moved.entry((row.turn, row.seq)).or_default();
        if row.arg == *events::MoveToZone::TO
            && let Value::Entity(bits) = row.value
        {
            *to = Some(Entity::from_bits(bits));
        } else if row.arg == *events::MoveToZone::CAUSE {
            *cause = Some(row.value);
        }
    }
    for row in &history.happened_rows {
        if row.event != *events::MoveToZone::ID || row.arg != *events::MoveToZone::OBJECT {
            continue;
        }
        let Some((to, cause)) = moved.get(&(row.turn, row.seq)) else {
            continue;
        };
        let (Some(to), Some(cause)) = (to, cause) else {
            continue;
        };
        if !answers.zones.contains(zones::ZoneName::Graveyard, *to) {
            continue;
        }
        let Value::Entity(bits) = row.value else {
            continue;
        };
        if !visible.contains(&current_of(bits)) {
            continue;
        }
        let _ = facts.add(
            datalog::Solver::DID_PUT_INTO_GRAVEYARD,
            vec![
                Value::Int(i64::from(row.turn)),
                Value::Int(i64::from(row.seq)),
                Value::Entity(bits),
                *cause,
            ],
        );
        let Some(_definition) = answers.definitions.get(Entity::from_bits(bits)).ok() else {
            continue;
        };
        let found = answers.entities.get(Entity::from_bits(bits)).ok();
        #[rustfmt::skip]
        let card_types = found
            .and_then(|found| found.get::<zones::LastKnown>())
            .map_or_else(|| answers.characteristics(Entity::from_bits(bits), true).types, |lk| lk.characteristics.types.clone());
        for card_type in &card_types {
            let _ = facts.add(
                datalog::CARD_TYPE,
                vec![
                    Value::Entity(bits),
                    Value::Sym(datalog::Solver::card_type_name(*card_type)),
                ],
            );
        }
        if let Some(found) = found {
            for subtype in datalog::Solver::known_subtypes(answers, Entity::from_bits(bits), &found)
            {
                let (relation, terms) = datalog::relations::subtype(bits, &subtype);
                let _ = facts.add(relation, terms);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::PLAYER;
    use crate::datalog;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::*;
    use frogmyr::Facts;
    use frogmyr::Value;
    use magic_vocabulary::logic::event::Event;

    use super::burial_facts;

    #[test]
    fn test_usage() -> TestResult {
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
            burial_facts(&answers.rules, p1.id, &mut facts);
            assert!(facts.contains(
                &datalog::CARD_TYPE,
                &[Value::Entity(bears.to_bits()), Value::Sym("Creature")],
            ));
        })
        .unwrap();

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([UNSUMMON]).mana_pool(mana![U]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        game.play([
            p1.cast(unsummon).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(HAND).of(p1));
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            burial_facts(&answers.rules, p1.id, &mut facts);
            assert!(
                !facts.contains(
                    &datalog::CARD_TYPE,
                    &[Value::Entity(bears.to_bits()), Value::Sym("Creature")],
                ),
                "only a card put into a graveyard is a buried card"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn buried_awakened_land_is_a_creature_in_solver_facts() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([COASTAL_DISCOVERY]).mana_pool(mana![5, U]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([p1.cast(discovery).accept()])?;
        game.tick();
        game.tick();
        game.play([
            TestPlayerActions::of(p1).targeting(forest).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        game.play([
            p2.cast(murder).targeting(forest).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.pass_priority()?;
        assert!(game.moved(forest).to(GRAVEYARD).of(p1));
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            burial_facts(&answers.rules, p1.id, &mut facts);
            assert!(
                facts.contains(
                    &datalog::CARD_TYPE,
                    &[Value::Entity(forest.to_bits()), Value::Sym("Creature")],
                ),
                "603.10a: the buried awakened land was a creature as it last existed"
            );
            let (elemental, terms) = datalog::relations::subtype(
                forest.to_bits(),
                *magic_vocabulary::prelude::ELEMENTAL,
            );
            assert!(
                facts.contains(&elemental, &terms),
                "603.10: the buried awakened land was an Elemental as it last existed"
            );
            let within = rules::happened(
                magic_vocabulary::card_text::subtype(magic_vocabulary::prelude::ELEMENTAL)
                    .provided(magic_vocabulary::DIE),
            )
            .within(rules::Window::ThisTurn);
            let pattern = &within.pattern;
            let window = within.window;
            let condition = rules::Condition::from(within.clone());
            let probe = events::AbilityContext {
                spell_or_ability: *forest,
            };
            assert!(
                answers.rules.eval_happened(pattern, window, &probe, None),
                "Rust interpreter: an Elemental died this turn"
            );
            let mut solver_facts = Facts::default();
            datalog::Solver::history_facts(&answers.rules, p1.id, &mut solver_facts);
            datalog::Solver::turn_facts(&answers.rules, &mut solver_facts);
            let _ = solver_facts.add(
                datalog::Solver::PLAY_CANDIDATE,
                vec![
                    Value::Entity(forest.to_bits()),
                    Value::Entity(forest.to_bits()),
                ],
            );
            let mut holds = Vec::new();
            let mut next_hold = 0;
            let root = datalog::Solver::happened_holds(
                &condition,
                datalog::X_VAR,
                &play_candidate(),
                &mut holds,
                &mut next_hold,
            )
            .unwrap();
            holds.extend(datalog::Ruleset::considered_rules());
            let derived = frogmyr::Program { rules: holds }.evaluate(&solver_facts).unwrap();
            assert!(
                derived.contains(
                    &root.rel,
                    &[
                        Value::Entity(forest.to_bits()),
                        Value::Entity(forest.to_bits())
                    ]
                ),
                "solver interpreter: an Elemental died this turn"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn cast_count_matches_in_solver_and_engine() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, LIGHTNING_BOLT]).mana_pool(mana![R, R]),
            P2,
        ]);
        let [bolt, other_bolt] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2),
            p1.cast(other_bolt).targeting(p2),
        ])?;
        game.read_rules(|answers, _legal| {
            let cast_within = rules::happened(PLAYER.cast(magic_vocabulary::card_text::spell()))
                .within(rules::Window::ThisTurn);
            let cast_condition =
                cast_within.clone().count().is(magic_vocabulary::terms::Value(2).or_more());
            let probe = events::AbilityContext {
                spell_or_ability: *bolt,
            };
            assert!(
                answers
                    .rules
                    .eval_happened(&cast_within.pattern, cast_within.window, &probe, None,),
                "Rust interpreter: two spells were cast this turn"
            );
            let creature_cast = rules::happened(
                PLAYER.cast(magic_vocabulary::card_text::spell() & magic_vocabulary::CREATURE),
            )
            .within(rules::Window::ThisTurn);
            assert!(
                !answers.rules.eval_happened(
                    &creature_cast.pattern,
                    creature_cast.window,
                    &probe,
                    None,
                ),
                "Rust interpreter: no creature spell was cast this turn"
            );
            let mut solver_facts = Facts::default();
            datalog::Solver::history_facts(&answers.rules, p1.id, &mut solver_facts);
            datalog::Solver::turn_facts(&answers.rules, &mut solver_facts);
            let mut holds = Vec::new();
            let mut next_hold = 0;
            let candidate = datalog::Solver::candidate_for::<events::Cast>()[0].head.clone();
            let _ = solver_facts.add(
                candidate.rel,
                vec![
                    Value::Sym(*events::Cast::ID),
                    Value::Entity(bolt.to_bits()),
                    Value::Entity(p1.id.to_bits()),
                ],
            );
            let root = datalog::Solver::happened_holds(
                &cast_condition,
                datalog::X_VAR,
                &candidate,
                &mut holds,
                &mut next_hold,
            )
            .unwrap();
            holds.extend(datalog::Ruleset::considered_rules());
            let derived = frogmyr::Program { rules: holds }.evaluate(&solver_facts).unwrap();
            assert!(
                derived.contains(
                    &root.rel,
                    &[
                        Value::Entity(bolt.to_bits()),
                        Value::Entity(p1.id.to_bits())
                    ]
                ),
                "solver interpreter: the caster cast another spell this turn"
            );
        })
        .unwrap();
        Ok(())
    }
}
