use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::cards;
use crate::legality;
use crate::rules;

pub fn translate_points_to_subject(
    condition: &rules::Condition,
    holder: Option<rules::ArgRef>,
    subject: &'static str,
) -> Option<Vec<Literal>> {
    let rules::Condition::PointsTo(component, reference) = condition else {
        return None;
    };
    if *component == rules::ComponentRef::relation::<cards::Controller>()
        && matches!(reference, rules::ArgRef::Arg(_))
        && holder.is_none_or(|held| *reference != held)
    {
        return Some(vec![Literal::Pos(Atom {
            rel: legality::DatalogLegality::YOU_CONTROL,
            terms: vec![Term::Var(subject)],
        })]);
    }
    let held = holder?;
    if *component == rules::ComponentRef::relation::<cards::Controller>()
        && let rules::ArgRef::ControllerOf(id) = reference
        && rules::ArgRef::Arg(*id) == held
    {
        let mut joined = vec![Literal::Pos(Atom {
            rel: legality::DatalogLegality::CONTROLLER,
            terms: vec![Term::Var(subject), Term::Var("W")],
        })];
        joined.push(Literal::Pos(Atom {
            rel: legality::DatalogLegality::CONTROLLER,
            terms: vec![
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
                Term::Var("W"),
            ],
        }));
        return Some(joined);
    }
    if *component == rules::ComponentRef::relation::<cards::Blocking>() && *reference == held {
        return Some(vec![Literal::Pos(Atom {
            rel: legality::DatalogLegality::BLOCKING,
            terms: vec![
                Term::Var(subject),
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
            ],
        })]);
    }
    None
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::rules;

    use super::translate_points_to_subject;

    #[test]
    fn test_usage() {
        let holder = Some(rules::ArgRef::Arg(events::BecomeTarget::SPELL_OR_ABILITY));
        let controller = events::BecomeTarget::SPELL_OR_ABILITY.controller();
        assert_eq!(
            translate_points_to_subject(
                &rules::points_to::<cards::Controller>(controller),
                holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Some(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CONTROLLER,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var("W"),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CONTROLLER,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                        Term::Var("W"),
                    ],
                }),
            ])
        );
        assert_eq!(
            translate_points_to_subject(
                &rules::points_to::<cards::Controller>(controller),
                None,
                legality::DatalogLegality::CARD_VAR
            ),
            None
        );
    }

    #[test]
    fn controller_of_an_event_player_is_the_viewer_fact() {
        let holder = Some(rules::ArgRef::Arg(events::Attack::ATTACKER));
        assert_eq!(
            translate_points_to_subject(
                &rules::points_to::<cards::Controller>(events::Attack::PLAYER),
                holder,
                legality::DatalogLegality::CARD_VAR
            ),
            Some(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::YOU_CONTROL,
                terms: vec![Term::Var(legality::DatalogLegality::CARD_VAR)],
            })])
        );
    }

    #[test]
    fn blocking_against_the_holder_points_at_the_holder() {
        let holder = Some(rules::ArgRef::Arg(events::AssignCombatDamage::SOURCE));
        let blocking = rules::points_to::<cards::Blocking>(events::AssignCombatDamage::SOURCE);
        assert_eq!(
            translate_points_to_subject(&blocking, holder, legality::DatalogLegality::CARD_VAR),
            Some(vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::BLOCKING,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                ],
            })])
        );
        let foreign = rules::points_to::<cards::Blocking>(events::AssignCombatDamage::TARGET);
        assert_eq!(
            translate_points_to_subject(&foreign, holder, legality::DatalogLegality::CARD_VAR),
            None
        );
        assert_eq!(
            translate_points_to_subject(&blocking, None, legality::DatalogLegality::CARD_VAR),
            None
        );
        assert_eq!(
            translate_points_to_subject(
                &rules::Condition::True,
                holder,
                legality::DatalogLegality::CARD_VAR
            ),
            None
        );
    }
}
