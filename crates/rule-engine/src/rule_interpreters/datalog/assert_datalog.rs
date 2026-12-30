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
        crate::datalog::bind_event_arguments::bind_event_arguments(event, &mut scope);
        let translated: Vec<frogmyr::Rule> = modifications
            .iter()
            .flat_map(|modification| {
                let crate::effects::Modification::Rule(change) = modification else {
                    panic!("a keyword modification must be a rule change: {modification:?}");
                };
                let keyed =
                    magic_vocabulary::logic::KeywordRuleChange::new(keyword, change.clone());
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
            crate::datalog::translate_restrictions::translate_restrictions(&restrictions, event);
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
    use crate::datalog::relations::*;
    use magic_vocabulary::logic::event::Event;

    use crate::rules::prelude::*;

    #[test]
    fn test_usage() {
        let expected = rules![
            violates(Play::ID, X, Y, play::NOT_OWN_TURN)
                <- candidate(Play::ID, X, Y), !active(Y)
        ];
        assert_datalog!(
            crate::restrictions::r305_3_own_turn::r305_3_own_turn(),
            expected
        );
    }
}
