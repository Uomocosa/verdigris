use frogmyr::Atom;
use frogmyr::Rule;
use frogmyr::Term;

use crate::events;
use crate::legality;
use crate::rules;

pub fn translate_trigger_count(
    filter: &rules::Condition,
    comparison: &rules::Comparison,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<Atom, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let (card, holder) = if candidate.rel == L::ATTACK_TRIGGER_CANDIDATE {
        (
            rules::ArgRef::Arg(events::Attack::ATTACKER),
            rules::ArgRef::Arg(events::Attack::PLAYER),
        )
    } else {
        (
            rules::ArgRef::Arg(events::Cast::SPELL),
            rules::ArgRef::Arg(events::Cast::CASTER),
        )
    };
    let legality_candidate = Atom {
        rel: candidate.rel,
        terms: vec![Term::Var(L::CARD_VAR), Term::Var(L::PLAYER_VAR)],
    };
    let head = L::count_holds(
        filter,
        comparison,
        &card,
        &holder,
        &legality_candidate,
        holds,
        next_hold,
    )?;
    Ok(Atom {
        rel: head.rel,
        terms: candidate.terms.clone(),
    })
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::CmpOp;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::cards;
    use crate::rules;

    use super::translate_trigger_count;

    #[test]
    fn test_usage() {
        use crate::legality::DatalogLegality as L;

        let candidate = Atom {
            rel: L::ATTACK_TRIGGER_CANDIDATE,
            terms: vec![
                Term::Var(L::ATTACKER_VAR),
                Term::Var(L::ATTACKED_PLAYER_VAR),
            ],
        };
        let filter = rules::has::<cards::Attacking>()
            & rules::has::<cards::OnBattlefield>()
            & rules::card_type(cards::CardType::Creature);
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let head = translate_trigger_count(
            &filter,
            &rules::Comparison::Exactly(1),
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(
            head,
            Atom {
                rel: L::holds_name(0),
                terms: candidate.terms.clone(),
            }
        );
        assert_eq!(holds.len(), 1);
        assert_eq!(holds[0].head, L::holds_head(0));
        assert!(holds[0].body.iter().any(|literal| matches!(literal, Literal::Count { .. })));
        assert!(holds[0].body.contains(&Literal::Cmp(
            Term::Var("N"),
            CmpOp::Eq,
            Term::Val(Value::Int(1))
        )));
        assert!(holds[0].body.contains(&Literal::Pos(Atom {
            rel: L::ATTACK_TRIGGER_CANDIDATE,
            terms: vec![Term::Var(L::CARD_VAR), Term::Var(L::PLAYER_VAR)],
        })));
    }
}
