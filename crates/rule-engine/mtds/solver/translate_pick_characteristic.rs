use crate::datalog;
use crate::events;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;
use magic_vocabulary::terms;

pub fn translate_pick_characteristic(
    answers: &rules::Rules,
    condition: &rules::Condition,
    context: events::AbilityContext,
) -> Result<Vec<Literal>, datalog::TranslationError> {
    let untranslatable = || datalog::TranslationError::Untranslatable(condition.clone());
    let rules::Condition::Characteristic(characteristic, comparison) = condition else {
        return Err(untranslatable());
    };
    let rules::Comparison::Characteristic(operator, of) = comparison else {
        return Err(untranslatable());
    };
    let terms::Subject::One(reference) = of.subject else {
        return Err(untranslatable());
    };
    let Some(rules::ArgValue::Entity(source)) = answers.resolve(reference, &context) else {
        return Err(untranslatable());
    };
    let name = match characteristic {
        rules::Characteristic::Power => "Power",
        rules::Characteristic::Toughness => "Toughness",
        rules::Characteristic::ManaValue => "ManaValue",
        rules::Characteristic::Loyalty => "Loyalty",
    };
    let other_name = match of.characteristic {
        rules::Characteristic::Power => "Power",
        rules::Characteristic::Toughness => "Toughness",
        rules::Characteristic::ManaValue => "ManaValue",
        rules::Characteristic::Loyalty => "Loyalty",
    };
    let translated = vec![
        Literal::Pos(Atom {
            rel: datalog::Solver::CHARACTERISTIC,
            terms: vec![
                Term::Var(datalog::X_VAR),
                Term::Val(Value::Sym(name)),
                Term::Var("N"),
            ],
        }),
        Literal::Pos(Atom {
            rel: datalog::Solver::CHARACTERISTIC,
            terms: vec![
                Term::Val(Value::Entity(source.to_bits())),
                Term::Val(Value::Sym(other_name)),
                Term::Var("M"),
            ],
        }),
        Literal::Cmp(Term::Var("N"), *operator, Term::Var("M")),
    ];
    Ok(translated)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use frogmyr::Atom;
    use frogmyr::CmpOp;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;
    use magic_vocabulary::THIS;

    use super::translate_pick_characteristic;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        let lesser = rules::power().is(rules::less_than(rules::power().of(THIS)));
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_characteristic(&answers.rules, &lesser, context),
                Ok(vec![
                    Literal::Pos(Atom {
                        rel: datalog::Solver::CHARACTERISTIC,
                        terms: vec![
                            Term::Var(datalog::X_VAR),
                            Term::Val(Value::Sym("Power")),
                            Term::Var("N"),
                        ],
                    }),
                    Literal::Pos(Atom {
                        rel: datalog::Solver::CHARACTERISTIC,
                        terms: vec![
                            Term::Val(Value::Entity(bears.to_bits())),
                            Term::Val(Value::Sym("Power")),
                            Term::Var("M"),
                        ],
                    }),
                    Literal::Cmp(Term::Var("N"), CmpOp::Lt, Term::Var("M")),
                ])
            );
        })
        .unwrap();
    }
}
