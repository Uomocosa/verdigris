#[cfg(test)]
use frogmyr::Rule;
#[cfg(test)]
use frogmyr::Scope;
#[cfg(test)]
use frogmyr::Term;
#[cfg(test)]
use vocabulary::rules::traits::event::Event;

#[cfg(test)]
use crate::events;
#[cfg(test)]
use crate::legality;
#[cfg(test)]
use crate::rules;

#[cfg(test)]
pub fn bind_event_arguments(event: &'static str, scope: &mut Scope) {
    let bind = |card: rules::ArgRef, holder: rules::ArgRef, scope: &mut Scope| {
        if let rules::ArgRef::Arg(id) = holder {
            scope.bind(id.0, Term::Var("P"));
        }
        if let rules::ArgRef::Arg(id) = card {
            scope.bind(id.0, Term::Var("C"));
        }
    };
    if event == *events::Attack::ID
        && let Some((card, holder)) = legality::DatalogLegality::event_refs::<events::Attack>()
    {
        bind(card, holder, scope);
    } else if event == *events::DeclareBlocker::ID
        && let Some((card, holder)) =
            legality::DatalogLegality::event_refs::<events::DeclareBlocker>()
    {
        bind(card, holder, scope);
    }
}

#[cfg(test)]
pub fn translate_restrictions(
    restrictions: &[rules::Restriction],
    event: &'static str,
) -> Vec<Rule> {
    let translated: Vec<Rule> = restrictions
        .iter()
        .flat_map(|restriction| {
            let mut scope = Scope::new(event);
            bind_event_arguments(event, &mut scope);
            match frogmyr::traits::to_datalog::ToDatalog::to_datalog(restriction, &mut scope) {
                Ok(rules) => scope.canonicalize(rules),
                Err(error) => panic!("could not translate {restriction:?}: {error}"),
            }
        })
        .collect();
    Scope::new(event).canonicalize(translated)
}

#[cfg(test)]
macro_rules! assert_datalog {
    ($restrictions:expr, $expected:expr) => {{
        let restrictions = $restrictions;
        let expected: Vec<frogmyr::Rule> = $expected;
        let event = match expected.first().and_then(|rule| rule.head.terms.first()) {
            Some(frogmyr::Term::Val(frogmyr::Value::Sym(event))) => *event,
            other => panic!("the first expected rule must start with an event symbol: {other:?}"),
        };
        let translated =
            crate::legality::assert_datalog::translate_restrictions(&restrictions, event);
        let canonical = frogmyr::Scope::new(event).canonicalize(expected);
        assert_eq!(
            translated, canonical,
            "translated: {translated:#?}\nexpected:  {canonical:#?}"
        );
    }};
}

#[cfg(test)]
pub(crate) use assert_datalog;

#[cfg(test)]
mod tests {
    use frogmyr::Scope;
    use frogmyr::Term;
    use vocabulary::rules::traits::event::Event;

    use crate::events;

    use super::bind_event_arguments;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new(*events::Attack::ID);
        bind_event_arguments(*events::Attack::ID, &mut scope);
        assert_eq!(scope.arg(events::Attack::ATTACKER.0), Term::Var("C"));

        let mut scope = Scope::new(*events::DeclareBlocker::ID);
        bind_event_arguments(*events::DeclareBlocker::ID, &mut scope);
        assert_eq!(scope.arg(events::DeclareBlocker::BLOCKER.0), Term::Var("C"));
        assert_eq!(
            scope.arg(events::DeclareBlocker::ATTACKER.0),
            Term::Var("P")
        );
    }
}
