use crate::logic;
use crate::terms;

pub fn events(definition: &logic::Definition) -> Vec<(terms::EventId, terms::ArgRef)> {
    let inner: Vec<logic::Condition> = match &**definition {
        logic::Condition::EventIs(event, holder) => return vec![(*event, *holder)],
        logic::Condition::Defines(named) => vec![(*(named.default)()).clone()],
        logic::Condition::All(conditions) | logic::Condition::Any(conditions) => conditions.clone(),
        logic::Condition::Not(condition) | logic::Condition::Of(_, condition) => {
            vec![(**condition).clone()]
        }
        _ => Vec::new(),
    };
    let mut found = Vec::new();
    for event in inner.into_iter().flat_map(|condition| events(&condition.into())) {
        if !found.contains(&event) {
            found.push(event);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use crate::ATTACKS;
    use crate::ATTACKS_ALONE;
    use crate::card_text;
    use crate::events;
    use crate::logic::event::Event;

    use super::events;

    #[test]
    fn test_usage() {
        let attack = [(events::Attack::ID, events::Attack::HOLDER)];
        assert_eq!(events(&ATTACKS), attack);
        assert_eq!(events(&ATTACKS_ALONE), attack);
        assert_eq!(events(&(ATTACKS_ALONE | ATTACKS)), attack);
        let no_event = card_text::count(card_text::attacking()).is(card_text::exactly(1));
        assert_eq!(events(&no_event.into()), []);
    }
}
