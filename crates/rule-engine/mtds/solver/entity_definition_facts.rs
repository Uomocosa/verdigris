use bevy::prelude::Entity;

use crate::cards;
use crate::datalog;
use crate::rules;
use crate::zones;
use frogmyr::Facts;
use frogmyr::Value;

pub fn entity_definition_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {
    use crate::datalog::Solver as L;

    let entity_value = Value::Entity(entity.to_bits());
    let mut add = |relation, terms| {
        let _ = facts.add(relation, terms);
    };
    if let Ok(definition) = answers.definitions.get(entity) {
        let found = answers.entities.get(entity).ok();
        let last_known = found.and_then(|found| found.get::<zones::LastKnown>());
        #[rustfmt::skip]
        let card_types = last_known.map_or_else(|| found.filter(|found| found.contains::<cards::OnBattlefield>() || answers.is_on_stack(entity)).map_or_else(|| definition.type_line.types.clone(), |_| answers.characteristics(entity, false).types), |lk| lk.characteristics.types.clone());
        for card_type in &card_types {
            let terms = vec![entity_value, Value::Sym(L::card_type_name(*card_type))];
            add(datalog::CARD_TYPE, terms);
        }
        let current = answers.characteristics(entity, true);
        for supertype in &current.supertypes {
            let (relation, terms) =
                datalog::relations::supertype(entity.to_bits(), L::supertype_name(*supertype));
            add(relation, terms);
        }
        let mana_value = i64::from(current.mana_value);
        let value = Value::Int(mana_value);
        let terms = vec![entity_value, Value::Sym("ManaValue"), value];
        add(L::CHARACTERISTIC, terms);
        let face_down = found.is_some_and(|found| found.get::<cards::FaceDown>().is_some());
        if !face_down {
            let terms = vec![
                entity_value,
                Value::Sym(magic_vocabulary::datalog::Symbols::interned_name(
                    &definition.name,
                )),
            ];
            add(datalog::NAME, terms);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::datalog;
    use crate::testing::*;
    use frogmyr::{Facts, Value};

    use super::entity_definition_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([P1.hand([FOREST, GRIZZLY_BEARS]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            entity_definition_facts(&answers.rules, &mut facts, *forest);
            assert!(facts.contains(
                &datalog::CARD_TYPE,
                &[Value::Entity(forest.to_bits()), Value::Sym("Land")]
            ));
            let (supertype, terms) = datalog::relations::supertype(forest.to_bits(), "Basic");
            assert!(facts.contains(&supertype, &terms));
            assert!(facts.contains(
                &datalog::Solver::CHARACTERISTIC,
                &[
                    Value::Entity(forest.to_bits()),
                    Value::Sym("ManaValue"),
                    Value::Int(0)
                ]
            ));
            let mut facts = Facts::default();
            entity_definition_facts(&answers.rules, &mut facts, *bears);
            assert!(facts.contains(
                &datalog::Solver::CHARACTERISTIC,
                &[
                    Value::Entity(bears.to_bits()),
                    Value::Sym("ManaValue"),
                    Value::Int(2)
                ]
            ));
        })
        .unwrap();
        Ok(())
    }
}
