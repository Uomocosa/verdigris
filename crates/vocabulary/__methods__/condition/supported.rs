use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;

use crate::cards;
use crate::datalog;
use crate::rules;

pub fn translate(
    condition: &rules::Condition,
    scope: &mut Scope,
    subject: Term,
) -> Option<Vec<Literal>> {
    let atom = |relation: frogmyr::Rel, terms: Vec<Term>| {
        vec![Literal::Pos(Atom {
            rel: relation,
            terms,
        })]
    };
    let mut term = |role: &rules::ArgRef| match role {
        rules::ArgRef::Arg(id) => scope.arg(**id),
        _ => subject,
    };
    match condition {
        rules::Condition::HasPriority(role) => {
            Some(atom(datalog::constants::PRIORITY, vec![term(role)]))
        }
        rules::Condition::ActivePlayer(role) => {
            Some(atom(datalog::constants::ACTIVE, vec![term(role)]))
        }
        rules::Condition::LandPlayAvailable(role) => Some(atom(
            datalog::constants::LAND_PLAY_AVAILABLE,
            vec![term(role)],
        )),
        rules::Condition::StackEmpty => {
            Some(atom(datalog::constants::STACK_EMPTY, vec![scope.player()]))
        }
        rules::Condition::CardType(card_type) => Some(atom(
            datalog::constants::CARD_TYPE,
            vec![
                subject,
                Term::Val(Value::Sym(datalog::Symbols::card_type(*card_type))),
            ],
        )),
        rules::Condition::StepIs(step) => Some(atom(
            datalog::constants::STEP,
            vec![Term::Val(Value::Sym(datalog::Symbols::step(*step)))],
        )),
        rules::Condition::InZone(zone, role) => Some(atom(
            datalog::constants::IN_ZONE,
            vec![
                subject,
                Term::Val(Value::Sym(datalog::Symbols::zone(*zone))),
                term(role),
            ],
        )),
        rules::Condition::PointsTo(component, role)
            if *component == rules::ComponentRef::relation::<cards::Owner>() =>
        {
            Some(atom(datalog::constants::OWNER, vec![subject, term(role)]))
        }
        rules::Condition::PointsTo(component, role)
            if *component == rules::ComponentRef::relation::<cards::Blocking>() =>
        {
            Some(atom(
                datalog::constants::BLOCKING,
                vec![subject, term(role)],
            ))
        }
        rules::Condition::PointsTo(component, rules::ArgRef::Arg(_))
            if *component == rules::ComponentRef::relation::<cards::Controller>() =>
        {
            Some(atom(datalog::constants::YOU_CONTROL, vec![subject]))
        }
        rules::Condition::PointsTo(component, rules::ArgRef::ControllerOf(id))
            if *component == rules::ComponentRef::relation::<cards::Controller>() =>
        {
            let controller = Term::Var("W");
            Some(vec![
                Literal::Pos(Atom {
                    rel: datalog::constants::CONTROLLER,
                    terms: vec![subject, controller],
                }),
                Literal::Pos(Atom {
                    rel: datalog::constants::CONTROLLER,
                    terms: vec![scope.arg(**id), controller],
                }),
            ])
        }
        rules::Condition::Is(rules::ArgRef::ControllerOf(id)) => Some(atom(
            datalog::constants::CONTROLLER,
            vec![scope.arg(**id), subject],
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::turns;
    use crate::zones;

    use super::translate;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new("305.1/play");
        scope.bind(events::Play::PLAYER.0, Term::Var("P"));
        let subject = scope.subject();
        let priority = translate(
            &rules::has_priority(events::Play::PLAYER),
            &mut scope,
            subject,
        )
        .unwrap();
        assert_eq!(
            priority,
            vec![Literal::Pos(Atom {
                rel: Rel("priority"),
                terms: vec![Term::Var("P")],
            })]
        );
        let card_type = translate(
            &rules::card_type(cards::CardType::Land),
            &mut scope,
            Term::Var("C"),
        )
        .unwrap();
        assert_eq!(
            card_type,
            vec![Literal::Pos(Atom {
                rel: Rel("card_type"),
                terms: vec![Term::Var("C"), Term::Val(Value::Sym("Land"))],
            })]
        );
    }

    #[test]
    fn atoms_use_the_projected_relation_names() {
        let mut scope = Scope::new("305.1/play");
        scope.bind(events::Play::PLAYER.0, Term::Var("P"));
        let subject = scope.subject();
        for (condition, relation) in [
            (rules::stack_empty(), Rel("stack_empty")),
            (rules::step_is(turns::Step::PrecombatMain), Rel("step")),
            (rules::active_player(events::Play::PLAYER), Rel("active")),
            (
                rules::land_play_available(events::Play::PLAYER),
                Rel("land_play_available"),
            ),
        ] {
            let literals = translate(&condition, &mut scope, subject).unwrap();
            let Literal::Pos(atom) = &literals[0] else {
                panic!("a translated atom must be positive: {literals:?}");
            };
            assert_eq!(atom.rel, relation);
        }
        let in_zone = translate(
            &rules::in_zone(zones::Zone::Hand, events::Play::PLAYER),
            &mut scope,
            subject,
        )
        .unwrap();
        assert_eq!(in_zone.len(), 1);
        let owner = translate(
            &rules::points_to::<cards::Owner>(events::Play::PLAYER),
            &mut scope,
            subject,
        )
        .unwrap();
        assert_eq!(owner.len(), 1);
        assert!(translate(&rules::Condition::True, &mut scope, subject).is_none());
    }

    #[test]
    fn controller_of_an_event_player_is_the_viewer_fact() {
        let mut scope = Scope::new("508.1a/attack");
        scope.bind(events::Attack::ATTACKER.0, Term::Var("C"));
        let subject = scope.subject();
        assert_eq!(
            translate(
                &rules::points_to::<cards::Controller>(events::Attack::PLAYER),
                &mut scope,
                subject
            ),
            Some(vec![Literal::Pos(Atom {
                rel: datalog::constants::YOU_CONTROL,
                terms: vec![Term::Var("C")],
            })])
        );
    }
}
