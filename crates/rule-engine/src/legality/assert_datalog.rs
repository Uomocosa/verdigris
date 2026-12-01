#[cfg(test)]
macro_rules! assert_datalog {
    ($restrictions:expr, $expected:expr) => {{
        let restrictions = $restrictions;
        let expected: Vec<frogmyr::Rule> = $expected;
        let event = match expected.first().and_then(|rule| rule.head.terms.first()) {
            Some(frogmyr::Term::Val(frogmyr::Value::Sym(event))) => *event,
            other => panic!("the first expected rule must start with an event symbol: {other:?}"),
        };
        let translated: Vec<frogmyr::Rule> = restrictions
            .iter()
            .flat_map(|restriction| {
                let mut scope = frogmyr::Scope::new(event);
                match frogmyr::traits::to_datalog::ToDatalog::to_datalog(restriction, &mut scope) {
                    Ok(rules) => scope.canonicalize(rules),
                    Err(error) => panic!("could not translate {restriction:?}: {error}"),
                }
            })
            .collect();
        let canonical = frogmyr::Scope::new(event).canonicalize(expected);
        assert_eq!(
            translated, canonical,
            "translated: {translated:#?}\nexpected:  {canonical:#?}"
        );
    }};
}

#[cfg(test)]
pub(crate) use assert_datalog;

// no test_usage necessary
