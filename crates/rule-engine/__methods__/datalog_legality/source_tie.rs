use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::legality;
use crate::rules;

pub fn source_tie(
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    change_holder: &rules::ArgRef,
) -> Option<Vec<Literal>> {
    if *change_holder == *card {
        return Some(vec![Literal::Pos(Atom {
            rel: legality::DatalogLegality::SOURCE,
            terms: vec![Term::Var(legality::DatalogLegality::CARD_VAR)],
        })]);
    }
    if *change_holder == *holder {
        return Some(vec![Literal::Pos(Atom {
            rel: legality::DatalogLegality::SOURCE,
            terms: vec![Term::Var(legality::DatalogLegality::PLAYER_VAR)],
        })]);
    }
    match change_holder {
        rules::ArgRef::ControllerOf(id) | rules::ArgRef::OwnerOf(id)
            if rules::ArgRef::Arg(*id) == *card =>
        {
            let relation = if matches!(change_holder, rules::ArgRef::ControllerOf(_)) {
                legality::DatalogLegality::CONTROLLER
            } else {
                legality::DatalogLegality::OWNER
            };
            Some(vec![
                Literal::Pos(Atom {
                    rel: relation,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var("SRC"),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::SOURCE,
                    terms: vec![Term::Var("SRC")],
                }),
            ])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;

    use super::source_tie;

    #[test]
    fn test_usage() {
        let card = rules::ArgRef::Arg(events::Play::CARD);
        let holder = rules::ArgRef::Arg(events::Play::PLAYER);
        assert!(source_tie(&card, &holder, &card).is_some());
        assert!(source_tie(&card, &holder, &holder).is_some());
        assert!(
            source_tie(
                &card,
                &holder,
                &rules::ArgRef::ControllerOf(events::Play::CARD),
            )
            .is_some()
        );
        assert!(source_tie(&card, &holder, &rules::ArgRef::OwnerOf(events::Play::CARD),).is_some());
        assert!(
            source_tie(&card, &holder, &rules::ArgRef::SourceOf(events::Play::CARD),).is_none()
        );
        assert!(
            source_tie(
                &card,
                &holder,
                &rules::ArgRef::ControllerOf(events::Play::PLAYER),
            )
            .is_none()
        );
    }
}
