use bevy::prelude::Entity;

use crate::cards;
use crate::rules;
use crate::zones;
use frogmyr::Facts;
use frogmyr::Value;

use crate::legality;

pub fn entity_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {
    let entity_value = Value::Entity(entity.to_bits());
    let _ = facts.add(legality::DatalogLegality::OBJECT, vec![entity_value]);
    if let Ok(definition) = answers.definitions.get(entity) {
        for card_type in &definition.type_line.types {
            let _ = facts.add(
                legality::DatalogLegality::CARD_TYPE,
                vec![
                    entity_value,
                    Value::Sym(legality::DatalogLegality::card_type_name(*card_type)),
                ],
            );
        }
        for subtype in &definition.type_line.subtypes {
            let (relation, terms) = legality::relations::subtype(entity.to_bits(), **subtype);
            let _ = facts.add(relation, terms);
        }
        for supertype in &definition.type_line.supertypes {
            let (relation, terms) = legality::relations::supertype(
                entity.to_bits(),
                legality::DatalogLegality::supertype_name(*supertype),
            );
            let _ = facts.add(relation, terms);
        }
    }
    if let Ok(found) = answers.entities.get(entity)
        && let Some(colors) = found.get::<cards::EffectiveColors>()
    {
        for color in colors.iter() {
            let (relation, terms) = legality::relations::color(
                entity.to_bits(),
                legality::DatalogLegality::color_name(*color),
            );
            let _ = facts.add(relation, terms);
        }
    }
    let zone_lookup = answers
        .entities
        .get(entity)
        .ok()
        .and_then(|found| found.get::<zones::InZone>().copied())
        .and_then(|in_zone| answers.zones.get(*in_zone).ok());
    if let Some((_, zone, owner)) = zone_lookup {
        if *zone == zones::Zone::Stack {
            let _ = facts.add(legality::DatalogLegality::ON_STACK, vec![entity_value]);
        }
        if let Some(owner) = owner {
            let _ = facts.add(
                legality::DatalogLegality::IN_ZONE,
                vec![
                    entity_value,
                    Value::Sym(legality::DatalogLegality::zone_name(*zone)),
                    Value::Entity((***owner).to_bits()),
                ],
            );
        }
    }
    if let Some(owner) =
        answers.entities.get(entity).ok().and_then(|found| found.get::<cards::Owner>())
    {
        let _ = facts.add(
            legality::DatalogLegality::OWNER,
            vec![entity_value, Value::Entity((***owner).to_bits())],
        );
    }
    legality::DatalogLegality::controller_facts(answers, facts, entity);
    legality::DatalogLegality::blocking_facts(answers, facts, entity);
    if let Ok(found) = answers.entities.get(entity) {
        if found.contains::<cards::OnBattlefield>() {
            for keyword in &answers.characteristics(entity).keywords {
                let _ = facts.add(
                    legality::DatalogLegality::HAS_KEYWORD,
                    vec![entity_value, Value::Sym(*keyword.id)],
                );
            }
        }
        if let Some(effective) = found.get::<cards::EffectivePT>() {
            for (name, value) in [
                ("Power", effective.power),
                ("Toughness", effective.toughness),
            ] {
                let _ = facts.add(
                    legality::DatalogLegality::CHARACTERISTIC,
                    vec![entity_value, Value::Sym(name), Value::Int(i64::from(value))],
                );
            }
        }
        let controller = rules::ComponentRef::relation::<cards::Controller>();
        if let Some(targets) = controller.target.and_then(|read| read(&found)) {
            for target in targets {
                let _ = facts.add(
                    legality::DatalogLegality::POINTS_TO,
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
            assert!(drake_facts.contains(
                &legality::DatalogLegality::CHARACTERISTIC,
                &[
                    Value::Entity(drake.to_bits()),
                    Value::Sym("Power"),
                    Value::Int(2)
                ]
            ));
            assert!(drake_facts.contains(
                &legality::DatalogLegality::CHARACTERISTIC,
                &[
                    Value::Entity(drake.to_bits()),
                    Value::Sym("Toughness"),
                    Value::Int(2)
                ]
            ));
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
