#[cfg(test)]
use frogmyr::Rule;
#[cfg(test)]
use frogmyr::Scope;

#[cfg(test)]
use crate::legality;
#[cfg(test)]
use crate::rules;

#[cfg(test)]
pub fn translate_restrictions(
    restrictions: &[rules::Restriction],
    event: &'static str,
) -> Vec<Rule> {
    let translated: Vec<Rule> = restrictions
        .iter()
        .flat_map(|restriction| {
            let mut scope = Scope::new(event);
            legality::bind_event_arguments::bind_event_arguments(event, &mut scope);
            match frogmyr::traits::to_datalog::ToDatalog::to_datalog(restriction, &mut scope) {
                Ok(rules) => scope.canonicalize(rules),
                Err(error) => panic!("could not translate {restriction:?}: {error}"),
            }
        })
        .collect();
    Scope::new(event).canonicalize(translated)
}

#[cfg(test)]
mod tests {
    use vocabulary::rules::traits::event::Event;

    use crate::events;
    use crate::rules;

    use super::translate_restrictions;

    #[test]
    fn test_usage() {
        let restrictions: &[rules::Restriction] = &[];
        assert_eq!(
            translate_restrictions(restrictions, *events::Play::ID),
            Vec::new()
        );
    }
}
