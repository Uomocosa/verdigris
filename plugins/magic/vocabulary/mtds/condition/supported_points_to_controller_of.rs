use crate::datalog;
use crate::logic;
use crate::terms;

use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Scope;
use frogmyr::Term;

pub fn supported_points_to_controller_of(
    condition: &logic::Condition,
    scope: &mut Scope,
    subject: Term,
) -> Option<Vec<Literal>> {
    let logic::Condition::PointsTo(_, terms::ArgRef::ControllerOf(id)) = condition else {
        return None;
    };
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

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use super::supported_points_to_controller_of;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Scope;
    use frogmyr::Term;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new(*events::Play::ID);
        scope.bind(*events::Play::CARD, Term::Var(datalog::constants::X_VAR));
        scope.bind(*events::Play::PLAYER, Term::Var(datalog::constants::Y_VAR));
        let condition = logic::Condition::PointsTo(
            logic::ComponentRef::relation::<terms::Controller>(),
            terms::ArgRef::ControllerOf(events::Play::PLAYER),
        );
        let subject = scope.subject();
        assert_eq!(
            supported_points_to_controller_of(&condition, &mut scope, subject),
            Some(vec![
                Literal::Pos(Atom {
                    rel: datalog::constants::CONTROLLER,
                    terms: vec![Term::Var(datalog::constants::X_VAR), Term::Var("W")],
                }),
                Literal::Pos(Atom {
                    rel: datalog::constants::CONTROLLER,
                    terms: vec![Term::Var(datalog::constants::Y_VAR), Term::Var("W")],
                }),
            ])
        );
    }
}
