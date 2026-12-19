use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;
use frogmyr::Facts;
use frogmyr::Value;

use crate::datalog;

pub fn entity_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {
    use crate::datalog::Solver as L;

    L::controller_facts(answers, facts, entity);
    L::counter_facts(answers, facts, entity);
    L::blocking_facts(answers, facts, entity);
    L::designation_facts(answers, facts, entity);
    let entity_value = Value::Entity(entity.to_bits());
    let mut add = |relation, terms| {
        let _ = facts.add(relation, terms);
    };
    add(L::OBJECT, vec![entity_value]);
    if let Ok(definition) = answers.definitions.get(entity) {
        let found = answers.entities.get(entity).ok();
        let last_known = found.and_then(|found| found.get::<zones::LastKnown>());
        #[rustfmt::skip]
        let card_types = last_known.map_or_else(|| found.filter(bevy::ecs::world::EntityRef::contains::<cards::OnBattlefield>).map_or_else(|| definition.type_line.types.clone(), |_| answers.characteristics(entity, false).types), |lk| lk.characteristics.types.clone());
        for card_type in &card_types {
            let terms = vec![entity_value, Value::Sym(L::card_type_name(*card_type))];
            add(L::CARD_TYPE, terms);
        }
        for supertype in &definition.type_line.supertypes {
            let (relation, terms) =
                datalog::relations::supertype(entity.to_bits(), L::supertype_name(*supertype));
            add(relation, terms);
        }
        let value = Value::Int(i64::from(definition.cost.mana_value()));
        let terms = vec![entity_value, Value::Sym("ManaValue"), value];
        add(L::CHARACTERISTIC, terms);
    }
    if let Ok(found) = answers.entities.get(entity) {
        let colors = found.get::<zones::LastKnown>().map_or_else(
            || {
                found
                    .get::<cards::EffectiveColors>()
                    .map_or_else(Vec::new, |effective| effective.iter().copied().collect())
            },
            |last_known| last_known.colors.clone(),
        );
        for color in &colors {
            let (relation, terms) =
                datalog::relations::color(entity.to_bits(), L::color_name(*color));
            add(relation, terms);
        }
        for subtype in L::known_subtypes(answers, entity, &found) {
            let (relation, terms) = datalog::relations::subtype(entity.to_bits(), *subtype);
            add(relation, terms);
        }
        if let Some((in_zone, zone, owner)) = found
            .get::<zones::InZone>()
            .copied()
            .and_then(|in_zone| answers.zones.get(*in_zone).ok().map(|found| (in_zone, found)))
            .map(|(in_zone, (_, zone, owner))| (in_zone, zone, owner))
        {
            if *zone == zones::ZoneName::Stack {
                add(L::ON_STACK, vec![entity_value]);
            }
            let holder = owner.map_or(*in_zone, |owner| ***owner);
            #[rustfmt::skip]
            add(L::IN_ZONE, vec![entity_value, Value::Sym(L::zone_name(*zone)), Value::Entity(holder.to_bits())]);
        }
        if let Some(zone_name) = L::cast_from_zone_name(answers, entity) {
            add(L::CAST_FROM, vec![entity_value, Value::Sym(zone_name)]);
        }
        if let Some(owner) = found.get::<cards::Owner>() {
            #[rustfmt::skip]
            add(L::OWNER, vec![entity_value, Value::Entity((***owner).to_bits())]);
        }
        if found.contains::<cards::OnBattlefield>() || found.contains::<zones::LastKnown>() {
            for keyword in &answers.characteristics(entity, true).keywords {
                add(L::HAS_KEYWORD, vec![entity_value, Value::Sym(*keyword.id)]);
            }
        }
        if let Some(effective) = found
            .get::<zones::LastKnown>()
            .and_then(|last_known| last_known.power_toughness)
            .or_else(|| found.get::<cards::EffectivePT>().map(|effective| **effective))
        {
            for (name, value) in [
                ("Power", effective.power),
                ("Toughness", effective.toughness),
            ] {
                #[rustfmt::skip]
                add(L::CHARACTERISTIC, vec![entity_value, Value::Sym(name), Value::Int(i64::from(value))]);
            }
        }
        let controller = rules::ComponentRef::relation::<cards::Controller>();
        if let Some(targets) = controller.target.and_then(|read| read(&found)) {
            for target in targets {
                add(
                    L::POINTS_TO,
                    vec![
                        Value::Entity(entity.to_bits()),
                        Value::Sym(controller.name),
                        Value::Entity(target.to_bits()),
                    ],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::datalog;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::testing::COASTAL_DISCOVERY;
    use crate::testing::FOREST;
    use crate::testing::IRON_GOLEM;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestPlayerActions;
    use crate::testing::TestResult;
    use crate::testing::WIND_DRAKE;
    use frogmyr::Facts;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::entity_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([FOREST]).battlefield([WIND_DRAKE, IRON_GOLEM]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).unwrap();
        let [golem] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(IRON_GOLEM).unwrap();
        game.pass_priority()?;
        let _ = game.read_rules(|answers, _legal| {
            let mut drake_facts = Facts::default();
            entity_facts(&answers.rules, &mut drake_facts, *drake);
            assert!(
                drake_facts.contains(&datalog::Solver::OBJECT, &[Value::Entity(drake.to_bits())])
            );
            assert!(drake_facts.contains(
                &datalog::Solver::CARD_TYPE,
                &[Value::Entity(drake.to_bits()), Value::Sym("Creature")]
            ));
            let (blue, terms) = datalog::relations::color(drake.to_bits(), "Blue");
            assert!(drake_facts.contains(&blue, &terms));
            assert!(drake_facts.contains(
                &datalog::Solver::HAS_KEYWORD,
                &[
                    Value::Entity(drake.to_bits()),
                    Value::Sym(*keywords::flying().id)
                ]
            ));
            for (name, value) in [("Power", 2), ("Toughness", 2), ("ManaValue", 3)] {
                assert!(drake_facts.contains(
                    &datalog::Solver::CHARACTERISTIC,
                    &[
                        Value::Entity(drake.to_bits()),
                        Value::Sym(name),
                        Value::Int(value)
                    ]
                ));
            }
            let controller = rules::ComponentRef::relation::<cards::Controller>();
            assert!(drake_facts.contains(
                &datalog::Solver::POINTS_TO,
                &[
                    Value::Entity(drake.to_bits()),
                    Value::Sym(controller.name),
                    Value::Entity((*p1).to_bits()),
                ]
            ));
            assert!(drake_facts.contains(
                &datalog::Solver::CONTROLLER,
                &[
                    Value::Entity(drake.to_bits()),
                    Value::Entity((*p1).to_bits()),
                ]
            ));
            let mut forest_facts = Facts::default();
            entity_facts(&answers.rules, &mut forest_facts, *forest);
            assert!(forest_facts.contains(
                &datalog::Solver::CARD_TYPE,
                &[Value::Entity(forest.to_bits()), Value::Sym("Land")]
            ));
            let (forest_subtype, terms) =
                datalog::relations::subtype(forest.to_bits(), *cards::FOREST);
            assert!(forest_facts.contains(&forest_subtype, &terms));
            let (forest_supertype, terms) =
                datalog::relations::supertype(forest.to_bits(), "Basic");
            assert!(forest_facts.contains(&forest_supertype, &terms));
            assert!(forest_facts.contains(
                &datalog::Solver::CHARACTERISTIC,
                &[
                    Value::Entity(forest.to_bits()),
                    Value::Sym("ManaValue"),
                    Value::Int(0)
                ]
            ));
            assert_eq!(
                forest_facts.matching(
                    &datalog::Solver::HAS_KEYWORD,
                    &[Term::Val(Value::Entity(forest.to_bits())), Term::Var("K")]
                ),
                Vec::<&Vec<Value>>::new()
            );
            let mut golem_facts = Facts::default();
            entity_facts(&answers.rules, &mut golem_facts, *golem);
            let (color_relation, _) = datalog::relations::color(golem.to_bits(), "Black");
            assert_eq!(
                golem_facts.matching(
                    &color_relation,
                    &[
                        Term::Val(Value::Entity(golem.to_bits())),
                        Term::Var("Color")
                    ]
                ),
                Vec::<&Vec<Value>>::new(),
                "CR 105.2c: a colorless object has no color facts"
            );
        });
        Ok(())
    }

    #[test]
    fn awakened_land_is_a_creature_in_solver_facts() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([COASTAL_DISCOVERY]).mana_pool(mana![5, U]),
            P2,
        ]);
        let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([p1.cast(discovery).accept()])?;
        game.tick();
        game.tick();
        game.play([
            TestPlayerActions::of(p1).targeting(forest).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        let _ = game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            entity_facts(&answers.rules, &mut facts, *forest);
            assert!(facts.contains(
                &datalog::Solver::CARD_TYPE,
                &[Value::Entity(forest.to_bits()), Value::Sym("Creature")]
            ));
            assert!(facts.contains(
                &datalog::Solver::CARD_TYPE,
                &[Value::Entity(forest.to_bits()), Value::Sym("Land")]
            ));
        });
        Ok(())
    }
}
