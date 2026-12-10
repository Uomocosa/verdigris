use crate::rules;
use frogmyr::Atom;

use crate::legality;

pub fn translate_source_holds(
    condition: &rules::Condition,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
    holds: &mut Vec<frogmyr::Rule>,
    next_hold: &mut usize,
) -> Result<Atom, legality::TranslationError> {
    let child = legality::DatalogLegality::translate_holds(
        condition,
        card,
        holder,
        legality::DatalogLegality::SOURCE_VAR,
        candidate,
        holds,
        next_hold,
    )?;
    Ok(legality::DatalogLegality::source_of_holds(
        child, candidate, holds, next_hold,
    ))
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::rules;
    use frogmyr::Literal;
    use frogmyr::Term;

    use super::translate_source_holds;

    #[test]
    fn test_usage() {
        let card = rules::ArgRef::Arg(events::BecomeTarget::TARGET);
        let holder = rules::ArgRef::Arg(events::BecomeTarget::SPELL_OR_ABILITY);
        let candidate = legality::DatalogLegality::candidate_for::<events::BecomeTarget>().head;
        let quality = rules::color(cards::Color::Black);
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
            rel: legality::DatalogLegality::SOURCE_OF,
            terms: vec![
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
                Term::Var(legality::DatalogLegality::SOURCE_VAR),
            ],
        })));
        assert_eq!(root, legality::DatalogLegality::holds_head(1));
    }
}
