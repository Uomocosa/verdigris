use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;
use magic_vocabulary::logic::ArgValue;

use crate::datalog;
use crate::events;
use crate::rules;

pub fn translate_negated_pick_condition(
    answers: &rules::Rules,
    inner: &rules::Condition,
    context: events::AbilityContext,
) -> Result<Vec<Vec<Literal>>, datalog::TranslationError> {
    if let rules::Condition::All(children) = inner {
        return children
            .iter()
            .map(|child| {
                datalog::Solver::translate_pick_condition(
                    answers,
                    &rules::Condition::Not(Box::new(child.clone())),
                    context,
                )
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|bodies| bodies.into_iter().flatten().collect());
    }
    if let rules::Condition::Is(reference) = inner {
        let entity = match answers.resolve(*reference, &context) {
            Some(ArgValue::Entity(found)) => Some(found),
            Some(ArgValue::ObjectOrPlayer(found)) => Some(found.entity()),
            Some(ArgValue::Player(player)) => Some(*player),
            _ => None,
        };
        let x = Term::Var(datalog::X_VAR);
        return Ok(entity.map_or_else(
            || vec![Vec::new()],
            |entity| {
                vec![vec![Literal::Cmp(
                    x,
                    CmpOp::Ne,
                    Term::Val(Value::Entity(entity.to_bits())),
                )]]
            },
        ));
    }
    match datalog::Solver::translate_subject_condition(inner, None, "X")?.as_deref() {
        Some([Literal::Pos(atom)]) => Ok(vec![vec![Literal::Neg(atom.clone())]]),
        _ => Err(datalog::TranslationError::Untranslatable(
            rules::Condition::Not(Box::new(inner.clone())),
        )),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    #[test]
    fn test_usage() {
        let (mut game, [_p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: Entity::PLACEHOLDER,
        };
        game.read_rules(|answers, _| {
            let land = datalog::Solver::translate_negated_pick_condition(
                &answers.rules,
                &rules::Condition::CardType(magic_vocabulary::terms::CardType::Land),
                context,
            )
            .unwrap();
            assert!(
                land.iter().flatten().any(|literal| matches!(literal, frogmyr::Literal::Neg(_))),
                "a negated card type is a negated literal: {land:?}"
            );
            let source = datalog::Solver::translate_negated_pick_condition(
                &answers.rules,
                &rules::Condition::Is(magic_vocabulary::THIS.into()),
                context,
            );
            assert!(source.is_ok(), "{source:?}");
        })
        .unwrap();
    }
}
