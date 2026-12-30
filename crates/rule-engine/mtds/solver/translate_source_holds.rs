use crate::rules;
use frogmyr::Atom;

use crate::datalog;

pub fn translate_source_holds(
    condition: &rules::Condition,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
    holds: &mut Vec<frogmyr::Rule>,
    next_hold: &mut usize,
) -> Result<Atom, datalog::TranslationError> {
    let child = datalog::Solver::translate_holds(
        condition,
        card,
        holder,
        datalog::Solver::SOURCE_VAR,
        candidate,
        holds,
        next_hold,
    )?;
    Ok(datalog::Solver::source_of_holds(
        child, candidate, holds, next_hold,
    ))
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use frogmyr::Literal;
    use frogmyr::Term;

    use super::translate_source_holds;

    #[test]
    fn test_usage() {
        let card = rules::ArgRef::Arg(events::BecomeTarget::TARGET);
        let holder = rules::ArgRef::Arg(events::BecomeTarget::TARGETED_BY);
        let candidate = datalog::Solver::candidate_for::<events::BecomeTarget>()[0].head.clone();
        let quality =
            rules::Condition::from(magic_vocabulary::card_text::color(cards::Color::Black));
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let root = translate_source_holds(
            &quality,
            &card,
            &holder,
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(next_hold, 2);
        assert!(holds[1].body.contains(&Literal::Pos(frogmyr::Atom {
            rel: datalog::Solver::SOURCE_OF,
            terms: vec![
                Term::Var(datalog::Y_VAR),
                Term::Var(datalog::Solver::SOURCE_VAR),
            ],
        })));
        assert_eq!(root, datalog::Solver::holds_head(1));
    }
}
