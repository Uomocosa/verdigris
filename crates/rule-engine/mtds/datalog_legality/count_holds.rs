use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;

use crate::legality;
use crate::rules;

const OBJECT: &str = "O";
const DEFENDING: &str = "D";

pub fn count_holds(
    filter: &rules::Condition,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<Atom, legality::TranslationError> {
    let head = legality::DatalogLegality::holds_head(*next_hold);
    *next_hold = next_hold.saturating_add(1);
    let mut body = vec![Literal::Pos(candidate.clone())];
    let parts = match filter {
        rules::Condition::All(children) => children.clone(),
        single => vec![single.clone()],
    };
    for part in &parts {
        let rules::Condition::PointsTo(_, rules::ArgRef::DefendingPlayerOf(id)) = part else {
            body.extend(legality::DatalogLegality::translate_condition(
                part, card, holder, OBJECT,
            )?);
            continue;
        };
        let attacker = if rules::ArgRef::Arg(*id) == *card {
            legality::DatalogLegality::CARD_VAR
        } else if rules::ArgRef::Arg(*id) == *holder {
            legality::DatalogLegality::PLAYER_VAR
        } else {
            return Err(legality::TranslationError::Untranslatable(part.clone()));
        };
        body.push(Literal::Pos(Atom {
            rel: vocabulary::datalog::constants::ATTACKING_PLAYER,
            terms: vec![Term::Var(attacker), Term::Var(DEFENDING)],
        }));
        body.push(Literal::Pos(Atom {
            rel: legality::DatalogLegality::CONTROLLER,
            terms: vec![Term::Var(OBJECT), Term::Var(DEFENDING)],
        }));
    }
    holds.push(Rule {
        head: head.clone(),
        body,
    });
    Ok(head)
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::rules;
    use crate::testing;

    use super::count_holds;

    #[test]
    fn test_usage() {
        let candidate = testing::play_candidate();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let lands = rules::card_type(cards::CardType::Land);
        let head = count_holds(
            &lands,
            &rules::ArgRef::Arg(events::Play::CARD),
            &rules::ArgRef::Arg(events::Play::PLAYER),
            &candidate,
            &mut holds,
            &mut next_hold,
        )
        .unwrap();
        assert_eq!(head, legality::DatalogLegality::holds_head(0));
        assert_eq!(holds.len(), 1);
        assert_eq!(next_hold, 1);
    }
}
