use crate::datalog;
use crate::logic;
use crate::terms;

use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;

pub fn supported(
    condition: &logic::Condition,
    scope: &mut Scope,
    subject: Term,
) -> Option<Vec<Literal>> {
    let atom = |relation: frogmyr::Rel, terms: Vec<Term>| {
        vec![Literal::Pos(Atom {
            rel: relation,
            terms,
        })]
    };
    let mut term = |role: &terms::ArgRef| match role {
        terms::ArgRef::Arg(id) => scope.arg(**id),
        _ => subject,
    };
    match condition {
        logic::Condition::HasPriority(role) => {
            Some(atom(datalog::constants::PRIORITY, vec![term(role)]))
        }
        logic::Condition::ActivePlayer(terms::ArgRef::ControllerOf(_)) => {
            condition.supported_active_player_of_controller(scope, subject)
        }
        logic::Condition::ActivePlayer(role) => {
            Some(atom(datalog::constants::ACTIVE, vec![term(role)]))
        }
        logic::Condition::LandPlayAvailable(role) => Some(atom(
            datalog::constants::LAND_PLAY_AVAILABLE,
            vec![term(role)],
        )),
        logic::Condition::StackEmpty => {
            Some(atom(datalog::constants::STACK_EMPTY, vec![scope.player()]))
        }
        logic::Condition::StackHasKeyword(_) => Some(condition.supported_stack_has_keyword()),
        logic::Condition::CardType(card_type) => Some(atom(
            datalog::constants::CARD_TYPE,
            vec![
                subject,
                Term::Val(Value::Sym(datalog::Symbols::card_type(*card_type))),
            ],
        )),
        logic::Condition::Color(color) => Some(atom(
            datalog::constants::COLOR,
            vec![
                subject,
                Term::Val(Value::Sym(datalog::Symbols::color(*color))),
            ],
        )),
        logic::Condition::Subtype(subtype) => Some(atom(
            datalog::constants::SUBTYPE,
            vec![subject, Term::Val(Value::Sym(**subtype))],
        )),
        logic::Condition::Supertype(supertype) => Some(atom(
            datalog::constants::SUPERTYPE,
            vec![
                subject,
                Term::Val(Value::Sym(datalog::Symbols::supertype(*supertype))),
            ],
        )),
        logic::Condition::StepIs(step) => Some(atom(
            datalog::constants::STEP,
            vec![Term::Val(Value::Sym(datalog::Symbols::step(*step)))],
        )),
        logic::Condition::InZone(zone, role) => Some(atom(
            datalog::constants::IN_ZONE,
            vec![
                subject,
                Term::Val(Value::Sym(datalog::Symbols::zone(*zone))),
                term(role),
            ],
        )),
        logic::Condition::PointsTo(component, role)
            if *component == logic::ComponentRef::relation::<terms::Owner>() =>
        {
            Some(atom(datalog::constants::OWNER, vec![subject, term(role)]))
        }
        logic::Condition::PointsTo(component, role)
            if *component == logic::ComponentRef::relation::<logic::Blocking>() =>
        {
            Some(atom(
                datalog::constants::BLOCKING,
                vec![subject, term(role)],
            ))
        }
        logic::Condition::PointsTo(component, terms::ArgRef::Arg(_))
            if *component == logic::ComponentRef::relation::<terms::Controller>() =>
        {
            Some(atom(datalog::constants::YOU_CONTROL, vec![subject]))
        }
        logic::Condition::PointsTo(component, terms::ArgRef::ControllerOf(_))
            if *component == logic::ComponentRef::relation::<terms::Controller>() =>
        {
            condition.supported_points_to_controller_of(scope, subject)
        }
        logic::Condition::Is(terms::ArgRef::ControllerOf(id)) => Some(atom(
            datalog::constants::CONTROLLER,
            vec![scope.arg(**id), subject],
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::SWAMP;
    use crate::card_text;
    use crate::datalog;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::supported;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new("305.1/play");
        scope.bind(*events::Play::PLAYER, Term::Var(datalog::constants::Y_VAR));
        let subject = scope.subject();
        let priority = supported(
            &card_text::has_priority(events::Play::PLAYER),
            &mut scope,
            subject,
        )
        .unwrap();
        assert_eq!(
            priority,
            vec![Literal::Pos(Atom {
                rel: Rel("priority"),
                terms: vec![Term::Var(datalog::constants::Y_VAR)],
            })]
        );
        let card_type = supported(
            &card_text::card_type(terms::CardType::Land),
            &mut scope,
            Term::Var(datalog::constants::X_VAR),
        )
        .unwrap();
        assert_eq!(
            card_type,
            vec![Literal::Pos(Atom {
                rel: Rel("card_type"),
                terms: vec![
                    Term::Var(datalog::constants::X_VAR),
                    Term::Val(Value::Sym("Land"))
                ],
            })]
        );
        let swamp = supported(
            &card_text::subtype(SWAMP),
            &mut scope,
            Term::Var(datalog::constants::X_VAR),
        );
        assert_eq!(
            swamp,
            Some(vec![Literal::Pos(Atom {
                rel: Rel("subtype"),
                terms: vec![
                    Term::Var(datalog::constants::X_VAR),
                    Term::Val(Value::Sym("205.3i/swamp"))
                ],
            })])
        );
        let basic = supported(
            &card_text::supertype(terms::Supertype::Basic),
            &mut scope,
            Term::Var(datalog::constants::X_VAR),
        );
        assert_eq!(
            basic,
            Some(vec![Literal::Pos(Atom {
                rel: Rel("supertype"),
                terms: vec![
                    Term::Var(datalog::constants::X_VAR),
                    Term::Val(Value::Sym("Basic"))
                ],
            })])
        );
    }

    #[test]
    fn atoms_use_the_projected_relation_names() {
        let mut scope = Scope::new("305.1/play");
        scope.bind(*events::Play::PLAYER, Term::Var(datalog::constants::Y_VAR));
        let subject = scope.subject();
        for (condition, relation) in [
            (card_text::stack_empty(), Rel("stack_empty")),
            (card_text::step_is(logic::Step::PrecombatMain), Rel("step")),
            (
                card_text::active_player(events::Play::PLAYER),
                Rel("active"),
            ),
            (
                card_text::land_play_available(events::Play::PLAYER),
                Rel("land_play_available"),
            ),
        ] {
            let literals = supported(&condition, &mut scope, subject).unwrap();
            let Literal::Pos(atom) = &literals[0] else {
                panic!("a translated atom must be positive: {literals:?}");
            };
            assert_eq!(atom.rel, relation);
        }
        let in_zone = supported(
            &card_text::in_zone(HAND.of(events::Play::PLAYER)),
            &mut scope,
            subject,
        )
        .unwrap();
        assert_eq!(in_zone.len(), 1);
        let owner = supported(
            &card_text::points_to::<terms::Owner>(events::Play::PLAYER),
            &mut scope,
            subject,
        )
        .unwrap();
        assert_eq!(owner.len(), 1);
        assert!(supported(&logic::Condition::True, &mut scope, subject).is_none());
    }

    #[test]
    fn controller_of_an_event_player_is_the_viewer_fact() {
        let mut scope = Scope::new("508.1a/attack");
        scope.bind(
            *events::Attack::ATTACKER,
            Term::Var(datalog::constants::X_VAR),
        );
        let subject = scope.subject();
        assert_eq!(
            supported(
                &card_text::points_to::<terms::Controller>(events::Attack::PLAYER),
                &mut scope,
                subject
            ),
            Some(vec![Literal::Pos(Atom {
                rel: datalog::constants::YOU_CONTROL,
                terms: vec![Term::Var(datalog::constants::X_VAR)],
            })])
        );
    }
}
