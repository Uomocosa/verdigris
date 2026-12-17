use crate::cards;
use crate::effects;
use crate::rules;

pub fn ordered_cost_changes(definition: &cards::CardDefinition) -> Vec<effects::Modification> {
    let mut changes = Vec::new();
    for continuous in definition.continuous_abilities() {
        let keep = match &continuous.modification {
            effects::Modification::Rule(rule) => matches!(
                rule.change,
                rules::Change::CostIncrease { .. } | rules::Change::CostReduction { .. }
            ),
            _ => false,
        };
        if keep {
            changes.push(effects::Modification::Continuous(Box::new(
                continuous.clone(),
            )));
        }
    }
    for modification in definition.keywords().flat_map(|keyword| keyword.abilities()) {
        let keep = match &modification {
            effects::Modification::Rule(rule) => matches!(
                rule.change,
                rules::Change::CostIncrease { .. } | rules::Change::CostReduction { .. }
            ),
            effects::Modification::Continuous(continuous) => match &continuous.modification {
                effects::Modification::Rule(rule) => matches!(
                    rule.change,
                    rules::Change::CostIncrease { .. } | rules::Change::CostReduction { .. }
                ),
                _ => false,
            },
            _ => false,
        };
        if keep {
            changes.push(modification);
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::effects;
    use crate::rules;
    use crate::testing::*;

    use super::ordered_cost_changes;

    #[test]
    fn test_usage() {
        let thalia = (THALIA_GUARDIAN_OF_THRABEN.definition)();
        let thalia_changes = ordered_cost_changes(&thalia);
        assert_eq!(thalia_changes.len(), 1);
        assert!(
            matches!(&thalia_changes[0], effects::Modification::Continuous(continuous)
            if matches!(&continuous.modification, effects::Modification::Rule(rule)
                if rule.change == rules::Change::CostIncrease {
                    amount: vocabulary::terms::CostAmount::from(cost![1]),
                })),
            "Thalia's printed continuous cost increase is ordinal 0: {thalia_changes:?}"
        );
        let frogmite = (FROGMITE.definition)();
        let frogmite_changes = ordered_cost_changes(&frogmite);
        assert_eq!(frogmite_changes.len(), 1);
        assert!(
            matches!(&frogmite_changes[0], effects::Modification::Rule(rule)
            if matches!(&rule.change, rules::Change::CostReduction {
                amount: vocabulary::terms::CostAmount {
                    per: Some(vocabulary::terms::Count::Matching(_)),
                    ..
                },
            })),
            "Frogmite's affinity keyword is ordinal 0: {frogmite_changes:?}"
        );
        let bears = (GRIZZLY_BEARS.definition)();
        assert_eq!(ordered_cost_changes(&bears), Vec::new());
    }
}
