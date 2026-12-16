use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;
use frogmyr::Facts;
use frogmyr::Value;

use crate::legality;

pub fn entity_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {
    use crate::legality::DatalogLegality as L;

    L::controller_facts(answers, facts, entity);
    L::counter_facts(answers, facts, entity);
    L::blocking_facts(answers, facts, entity);
    let entity_value = Value::Entity(entity.to_bits());
    let mut add = |relation, terms| {
        let _ = facts.add(relation, terms);
    };
    add(L::OBJECT, vec![entity_value]);
    if let Ok(definition) = answers.definitions.get(entity) {
        for card_type in &definition.type_line.types {
            let terms = vec![entity_value, Value::Sym(L::card_type_name(*card_type))];
            add(L::CARD_TYPE, terms);
        }
        for supertype in &definition.type_line.supertypes {
            let (relation, terms) =
                legality::relations::supertype(entity.to_bits(), L::supertype_name(*supertype));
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
                legality::relations::color(entity.to_bits(), L::color_name(*color));
            add(relation, terms);
        }
        let effective_subtypes = found.get::<cards::EffectiveSubtypes>();
        for subtype in found.get::<zones::LastKnown>().map_or_else(
            || effective_subtypes.map_or_else(Vec::new, |e| e.iter_known().collect()),
            |last_known| last_known.subtypes.iter_known().collect(),
        ) {
            let (relation, terms) = legality::relations::subtype(entity.to_bits(), *subtype);
            add(relation, terms);
        }
        if let Some((_, zone, owner)) = found
            .get::<zones::InZone>()
            .copied()
            .and_then(|in_zone| answers.zones.get(*in_zone).ok())
        {
            if *zone == zones::ZoneName::Stack {
                add(L::ON_STACK, vec![entity_value]);
            }
            if let Some(owner) = owner {
                #[rustfmt::skip]
                add(L::IN_ZONE, vec![entity_value, Value::Sym(L::zone_name(*zone)), Value::Entity((***owner).to_bits())]);
            }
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
    use crate::keywords;
    use crate::legality;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::IRON_GOLEM;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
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
            entity_facts(answers, &mut drake_facts, *drake);
            assert!(drake_facts.contains(
                &legality::DatalogLegality::OBJECT,
                &[Value::Entity(drake.to_bits())]
            ));
            assert!(drake_facts.contains(
                &legality::DatalogLegality::CARD_TYPE,
                &[Value::Entity(drake.to_bits()), Value::Sym("Creature")]
            ));
            let (blue, terms) = legality::relations::color(drake.to_bits(), "Blue");
            assert!(drake_facts.contains(&blue, &terms));
            assert!(drake_facts.contains(
                &legality::DatalogLegality::HAS_KEYWORD,
                &[
                    Value::Entity(drake.to_bits()),
                    Value::Sym(*keywords::flying().id)
                ]
            ));
            for (name, value) in [("Power", 2), ("Toughness", 2), ("ManaValue", 3)] {
                assert!(drake_facts.contains(
                    &legality::DatalogLegality::CHARACTERISTIC,
                    &[
                        Value::Entity(drake.to_bits()),
                        Value::Sym(name),
                        Value::Int(value)
                    ]
                ));
            }
            let controller = rules::ComponentRef::relation::<cards::Controller>();
            assert!(drake_facts.contains(
                &legality::DatalogLegality::POINTS_TO,
                &[
                    Value::Entity(drake.to_bits()),
                    Value::Sym(controller.name),
                    Value::Entity((*p1).to_bits()),
                ]
            ));
            assert!(drake_facts.contains(
                &legality::DatalogLegality::CONTROLLER,
                &[
                    Value::Entity(drake.to_bits()),
                    Value::Entity((*p1).to_bits()),
                ]
            ));
            let mut forest_facts = Facts::default();
            entity_facts(answers, &mut forest_facts, *forest);
            assert!(forest_facts.contains(
                &legality::DatalogLegality::CARD_TYPE,
                &[Value::Entity(forest.to_bits()), Value::Sym("Land")]
            ));
            let (forest_subtype, terms) =
                legality::relations::subtype(forest.to_bits(), *cards::FOREST);
            assert!(forest_facts.contains(&forest_subtype, &terms));
            let (forest_supertype, terms) =
                legality::relations::supertype(forest.to_bits(), "Basic");
            assert!(forest_facts.contains(&forest_supertype, &terms));
            assert!(forest_facts.contains(
                &legality::DatalogLegality::CHARACTERISTIC,
                &[
                    Value::Entity(forest.to_bits()),
                    Value::Sym("ManaValue"),
                    Value::Int(0)
                ]
            ));
            assert_eq!(
                forest_facts.matching(
                    &legality::DatalogLegality::HAS_KEYWORD,
                    &[Term::Val(Value::Entity(forest.to_bits())), Term::Var("K")]
                ),
                Vec::<&Vec<Value>>::new()
            );
            let mut golem_facts = Facts::default();
            entity_facts(answers, &mut golem_facts, *golem);
            let (color_relation, _) = legality::relations::color(golem.to_bits(), "Black");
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
}
