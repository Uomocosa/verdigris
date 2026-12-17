#[cfg(test)]
use frogmyr::Scope;
#[cfg(test)]
use frogmyr::Term;
#[cfg(test)]
use vocabulary::logic::event::Event;

#[cfg(test)]
use crate::datalog;
#[cfg(test)]
use crate::events;
#[cfg(test)]
use crate::rules;

#[cfg(test)]
pub fn bind_event_arguments(event: &'static str, scope: &mut Scope) {
    let bind = |card: rules::ArgRef, holder: rules::ArgRef, scope: &mut Scope| {
        if let rules::ArgRef::Arg(id) = holder {
            scope.bind(*id, Term::Var(datalog::Solver::Y_VAR));
        }
        if let rules::ArgRef::Arg(id) = card {
            scope.bind(*id, Term::Var(datalog::Solver::X_VAR));
        }
    };
    if event == *events::Attack::ID
        && let Some((card, holder)) = datalog::Solver::event_refs::<events::Attack>()
    {
        bind(card, holder, scope);
    } else if event == *events::Activate::ID
        && let Some((card, holder)) = datalog::Solver::event_refs::<events::Activate>()
    {
        bind(card, holder, scope);
    } else if event == *events::DeclareBlocker::ID
        && let Some((card, holder)) = datalog::Solver::event_refs::<events::DeclareBlocker>()
    {
        bind(card, holder, scope);
    } else if event == *events::Play::ID
        && let Some((card, holder)) = datalog::Solver::event_refs::<events::Play>()
    {
        bind(card, holder, scope);
    } else if event == *events::Cast::ID
        && let Some((card, holder)) = datalog::Solver::event_refs::<events::Cast>()
    {
        bind(card, holder, scope);
    } else if event == *events::AssignCombatDamage::ID
        && let Some((card, holder)) = datalog::Solver::event_refs::<events::AssignCombatDamage>()
    {
        bind(card, holder, scope);
    } else if event == *events::Sacrifice::ID
        && let Some((card, holder)) = datalog::Solver::event_refs::<events::Sacrifice>()
    {
        bind(card, holder, scope);
    } else if event == *events::BecomeTarget::ID
        && let Some((card, holder)) = datalog::Solver::event_refs::<events::BecomeTarget>()
    {
        bind(card, holder, scope);
    } else if event == *events::Destroy::ID
        && let Some((card, holder)) = datalog::Solver::event_refs::<events::Destroy>()
    {
        bind(card, holder, scope);
    } else if event == *rules::Hooked::<events::OpeningHandAction>::ID
        && let Some((card, holder)) =
            datalog::Solver::event_refs::<rules::Hooked<events::OpeningHandAction>>()
    {
        bind(card, holder, scope);
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use frogmyr::Scope;
    use frogmyr::Term;
    use vocabulary::logic::event::Event;

    use crate::events;
    use crate::rules;

    use super::bind_event_arguments;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new(*events::Attack::ID);
        bind_event_arguments(*events::Attack::ID, &mut scope);
        assert_eq!(
            scope.arg(*events::Attack::ATTACKER),
            Term::Var(datalog::Solver::X_VAR)
        );

        let mut scope = Scope::new(*events::Activate::ID);
        bind_event_arguments(*events::Activate::ID, &mut scope);
        assert_eq!(
            scope.arg(*events::Activate::PERMANENT),
            Term::Var(datalog::Solver::X_VAR)
        );
        assert_eq!(
            scope.arg(*events::Activate::PLAYER),
            Term::Var(datalog::Solver::Y_VAR)
        );

        let mut scope = Scope::new(*events::DeclareBlocker::ID);
        bind_event_arguments(*events::DeclareBlocker::ID, &mut scope);
        assert_eq!(
            scope.arg(*events::DeclareBlocker::BLOCKER),
            Term::Var(datalog::Solver::X_VAR)
        );
        assert_eq!(
            scope.arg(*events::DeclareBlocker::ATTACKER),
            Term::Var(datalog::Solver::Y_VAR)
        );

        let mut scope = Scope::new(*events::Play::ID);
        bind_event_arguments(*events::Play::ID, &mut scope);
        assert_eq!(
            scope.arg(*events::Play::CARD),
            Term::Var(datalog::Solver::X_VAR)
        );
        assert_eq!(
            scope.arg(*events::Play::PLAYER),
            Term::Var(datalog::Solver::Y_VAR)
        );

        let mut scope = Scope::new(*events::Cast::ID);
        bind_event_arguments(*events::Cast::ID, &mut scope);
        assert_eq!(
            scope.arg(*events::Cast::SPELL),
            Term::Var(datalog::Solver::X_VAR)
        );
        assert_eq!(
            scope.arg(*events::Cast::CASTER),
            Term::Var(datalog::Solver::Y_VAR)
        );

        let mut scope = Scope::new(*events::AssignCombatDamage::ID);
        bind_event_arguments(*events::AssignCombatDamage::ID, &mut scope);
        assert_eq!(
            scope.arg(*events::AssignCombatDamage::TARGET),
            Term::Var(datalog::Solver::X_VAR)
        );
        assert_eq!(
            scope.arg(*events::AssignCombatDamage::SOURCE),
            Term::Var(datalog::Solver::Y_VAR)
        );

        let mut scope = Scope::new(*events::Sacrifice::ID);
        bind_event_arguments(*events::Sacrifice::ID, &mut scope);
        assert_eq!(
            scope.arg(*events::Sacrifice::PERMANENT),
            Term::Var(datalog::Solver::X_VAR)
        );
        assert_eq!(
            scope.arg(*events::Sacrifice::CAUSE),
            Term::Var(datalog::Solver::Y_VAR)
        );

        let mut scope = Scope::new(*events::BecomeTarget::ID);
        bind_event_arguments(*events::BecomeTarget::ID, &mut scope);
        assert_eq!(
            scope.arg(*events::BecomeTarget::TARGET),
            Term::Var(datalog::Solver::X_VAR)
        );
        assert_eq!(
            scope.arg(*events::BecomeTarget::TARGETED_BY),
            Term::Var(datalog::Solver::Y_VAR)
        );

        let mut scope = Scope::new(*events::Destroy::ID);
        bind_event_arguments(*events::Destroy::ID, &mut scope);
        assert_eq!(
            scope.arg(*events::Destroy::PERMANENT),
            Term::Var(datalog::Solver::X_VAR)
        );
        assert_eq!(
            scope.arg(*events::Destroy::CAUSE),
            Term::Var(datalog::Solver::Y_VAR)
        );

        let event = *rules::Hooked::<events::OpeningHandAction>::ID;
        let mut scope = Scope::new(event);
        bind_event_arguments(event, &mut scope);
        assert_eq!(
            scope.arg(*rules::Hooked::<events::OpeningHandAction>::CARD),
            Term::Var(datalog::Solver::X_VAR)
        );
        assert_eq!(
            scope.arg(*rules::Hooked::<events::OpeningHandAction>::PLAYER),
            Term::Var(datalog::Solver::Y_VAR)
        );
    }
}
