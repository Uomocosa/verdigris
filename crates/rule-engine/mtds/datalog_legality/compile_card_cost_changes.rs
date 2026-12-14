use bevy::prelude::Entity;
use frogmyr::Rule;

use crate::legality;
use crate::rules;

pub fn compile_card_cost_changes(
    answers: &rules::Rules,
    source: Entity,
) -> Result<Vec<Rule>, legality::TranslationError> {
    let Ok(definition) = answers.definitions.get(source) else {
        return Ok(Vec::new());
    };
    let entries = legality::DatalogLegality::ordered_cost_changes(definition);
    let mut compiled = Vec::new();
    for (ordinal, entry) in entries.iter().enumerate() {
        compiled.extend(legality::DatalogLegality::compile_cost_change_entry(
            answers, source, ordinal, entry,
        )?);
    }
    Ok(compiled)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::legality;
    use crate::testing::*;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::compile_card_cost_changes;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([FROGMITE]),
            P2,
        ]);
        let [thalia] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)?;
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let thalia_rules = compile_card_cost_changes(answers, *thalia).unwrap();
            assert_eq!(thalia_rules.len(), 1);
            assert_eq!(*thalia_rules[0].head.rel, "cost_change");
            assert_eq!(
                thalia_rules[0].head.terms,
                vec![
                    Term::Var("C"),
                    Term::Val(Value::Entity(thalia.to_bits())),
                    Term::Val(Value::Int(0)),
                    Term::Val(Value::Int(1)),
                ]
            );
            assert!(thalia_rules[0].body.iter().any(|literal| matches!(
                literal,
                Literal::Pos(atom) if *atom.rel == *legality::DatalogLegality::IN_ZONE
            )));
            let frogmite_rules = compile_card_cost_changes(answers, *frogmite).unwrap();
            assert_eq!(
                frogmite_rules.len(),
                2,
                "controlled-by-you splits into a player branch and a controller branch"
            );
            for rule in &frogmite_rules {
                assert_eq!(
                    rule.head.terms[0],
                    Term::Val(Value::Entity(frogmite.to_bits()))
                );
                assert_eq!(rule.head.terms[3], Term::Var("Times"));
                assert!(
                    rule.body.iter().any(|literal| matches!(literal, Literal::Count { .. })),
                    "affinity counts matching artifacts: {rule:?}"
                );
                assert!(rule.body.iter().any(|literal| matches!(
                    literal,
                    Literal::Pos(atom) if *atom.rel == *legality::DatalogLegality::ON_STACK
                )));
            }
        })
        .unwrap();
        Ok(())
    }
}
