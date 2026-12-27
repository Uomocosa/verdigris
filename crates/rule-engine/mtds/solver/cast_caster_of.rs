use crate::rules;

pub fn cast_caster_of(inner: &rules::EventPattern) -> Option<rules::Players> {
    match inner {
        rules::EventPattern::Cast { caster } => Some(*caster),
        rules::EventPattern::Provided(provided) => {
            let named = vocabulary::logic::Definition::<vocabulary::logic::NoRoles>::from(
                provided.definition.clone(),
            )
            .named();
            if !named
                .is_some_and(|named| Some(named.id) == vocabulary::CAST.named().map(|cast| cast.id))
            {
                return None;
            }
            match &*provided.subject {
                rules::Condition::IsOneOfThesePlayers(set)
                | rules::Condition::ControlledBy(set) => Some(*set),
                rules::Condition::All(children) => children.iter().find_map(|child| match child {
                    rules::Condition::IsOneOfThesePlayers(set)
                    | rules::Condition::ControlledBy(set) => Some(*set),
                    _ => None,
                }),
                _ => None,
            }
        }
        _ => None,
    }
}

// no test_usage necessary
