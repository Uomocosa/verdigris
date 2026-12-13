use frogmyr::Literal;
use frogmyr::Term;

use crate::legality;
use crate::rules;

pub fn translate_trigger_atom(
    condition: &rules::Condition,
    subject: &'static str,
) -> Result<Vec<Literal>, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let untranslatable = || legality::TranslationError::Untranslatable(condition.clone());
    let Some(literals) = L::translate_subject_condition(condition, None, subject)? else {
        return Err(untranslatable());
    };
    let legality_var =
        |term: &Term| *term == Term::Var(L::PLAYER_VAR) || *term == Term::Var(L::CARD_VAR);
    let leaks = literals.iter().any(|literal| match literal {
        Literal::Pos(atom) | Literal::Neg(atom) => {
            *atom.rel == *L::YOU_CONTROL || atom.terms.iter().any(legality_var)
        }
        Literal::Cmp(left, _, right) => legality_var(left) || legality_var(right),
        Literal::Count { .. } => true,
    });
    if leaks {
        Err(untranslatable())
    } else {
        Ok(literals)
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::rules;

    use super::translate_trigger_atom;

    #[test]
    fn test_usage() {
        use crate::legality::DatalogLegality as L;

        assert_eq!(
            translate_trigger_atom(&rules::card_type(cards::CardType::Instant), L::SPELL_VAR),
            Ok(vec![Literal::Pos(Atom {
                rel: L::CARD_TYPE,
                terms: vec![Term::Var(L::SPELL_VAR), Term::Val(Value::Sym("Instant")),],
            })])
        );
        let viewer_relative = rules::points_to::<cards::Controller>(events::Play::PLAYER);
        assert_eq!(
            translate_trigger_atom(&viewer_relative, L::SPELL_VAR),
            Err(legality::TranslationError::Untranslatable(viewer_relative))
        );
    }
}
