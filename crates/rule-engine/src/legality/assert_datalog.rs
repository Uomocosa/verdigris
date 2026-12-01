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
    } else if event == *events::Play::ID
        && let Some((card, holder)) = legality::DatalogLegality::event_refs::<events::Play>()
    {
        bind(card, holder, scope);
    } else if event == *events::Cast::ID
        && let Some((card, holder)) = legality::DatalogLegality::event_refs::<events::Cast>()
    {
        bind(card, holder, scope);
    } else if event == *events::AssignCombatDamage::ID
        && let Some((card, holder)) =
            legality::DatalogLegality::event_refs::<events::AssignCombatDamage>()
    {
        bind(card, holder, scope);
    } else if event == *events::Sacrifice::ID
        && let Some((card, holder)) = legality::DatalogLegality::event_refs::<events::Sacrifice>()
    {
        bind(card, holder, scope);
    } else if event == *events::BecomeTarget::ID
        && let Some((card, holder)) =
            legality::DatalogLegality::event_refs::<events::BecomeTarget>()
    {
        bind(card, holder, scope);
    } else if event == *events::Destroy::ID
        && let Some((card, holder)) = legality::DatalogLegality::event_refs::<events::Destroy>()
    {
        bind(card, holder, scope);
    } else if event == *rules::Hooked::<events::OpeningHandAction>::ID
        && let Some((card, holder)) =
            legality::DatalogLegality::event_refs::<rules::Hooked<events::OpeningHandAction>>()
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
    (keyword: $keyword:expr, $modifications:expr, $expected:expr) => {{
        let keyword = $keyword;
        let modifications: Vec<crate::effects::Modification> = $modifications;
        let expected: Vec<frogmyr::Rule> = $expected;
        let event = match expected.first().and_then(|rule| rule.head.terms.first()) {
            Some(frogmyr::Term::Val(frogmyr::Value::Sym(event))) => *event,
            other => panic!("the first expected rule must start with an event symbol: {other:?}"),
        };
        let mut scope = frogmyr::Scope::new(event);
        crate::legality::assert_datalog::bind_event_arguments(event, &mut scope);
        let translated: Vec<frogmyr::Rule> = modifications
            .iter()
            .flat_map(|modification| {
                let crate::effects::Modification::Rule(change) = modification else {
                    panic!("a keyword modification must be a rule change: {modification:?}");
                };
                let keyed = vocabulary::rules::KeywordRuleChange::new(keyword, change.clone());
                match frogmyr::traits::to_datalog::ToDatalog::to_datalog(&keyed, &mut scope) {
                    Ok(rules) => scope.canonicalize(rules),
                    Err(error) => panic!("could not translate {keyed:?}: {error}"),
                }
            })
            .collect();
        let translated = frogmyr::Scope::new(event).canonicalize(translated);
        let canonical = frogmyr::Scope::new(event).canonicalize(expected);
        assert_eq!(
            translated, canonical,
            "translated: {translated:#?}\nexpected:  {canonical:#?}"
        );
    }};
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

        let mut scope = Scope::new(*events::Play::ID);
        bind_event_arguments(*events::Play::ID, &mut scope);
        assert_eq!(scope.arg(events::Play::CARD.0), Term::Var("C"));
        assert_eq!(scope.arg(events::Play::PLAYER.0), Term::Var("P"));

        let mut scope = Scope::new(*events::Cast::ID);
        bind_event_arguments(*events::Cast::ID, &mut scope);
        assert_eq!(scope.arg(events::Cast::SPELL.0), Term::Var("C"));
        assert_eq!(scope.arg(events::Cast::CASTER.0), Term::Var("P"));

        let mut scope = Scope::new(*events::AssignCombatDamage::ID);
        bind_event_arguments(*events::AssignCombatDamage::ID, &mut scope);
        assert_eq!(
            scope.arg(events::AssignCombatDamage::TARGET.0),
            Term::Var("C")
        );
        assert_eq!(
            scope.arg(events::AssignCombatDamage::SOURCE.0),
            Term::Var("P")
        );

        let mut scope = Scope::new(*events::Sacrifice::ID);
        bind_event_arguments(*events::Sacrifice::ID, &mut scope);
        assert_eq!(scope.arg(events::Sacrifice::PERMANENT.0), Term::Var("C"));
        assert_eq!(scope.arg(events::Sacrifice::CAUSE.0), Term::Var("P"));

        let mut scope = Scope::new(*events::BecomeTarget::ID);
        bind_event_arguments(*events::BecomeTarget::ID, &mut scope);
        assert_eq!(scope.arg(events::BecomeTarget::TARGET.0), Term::Var("C"));
        assert_eq!(
            scope.arg(events::BecomeTarget::SPELL_OR_ABILITY.0),
            Term::Var("P")
        );

        let mut scope = Scope::new(*events::Destroy::ID);
        bind_event_arguments(*events::Destroy::ID, &mut scope);
        assert_eq!(scope.arg(events::Destroy::PERMANENT.0), Term::Var("C"));
        assert_eq!(scope.arg(events::Destroy::CAUSE.0), Term::Var("P"));

        let event = *crate::rules::Hooked::<events::OpeningHandAction>::ID;
        let mut scope = Scope::new(event);
        bind_event_arguments(event, &mut scope);
        assert_eq!(
            scope.arg(crate::rules::Hooked::<events::OpeningHandAction>::CARD.0),
            Term::Var("C")
        );
        assert_eq!(
            scope.arg(crate::rules::Hooked::<events::OpeningHandAction>::PLAYER.0),
            Term::Var("P")
        );
    }
}
