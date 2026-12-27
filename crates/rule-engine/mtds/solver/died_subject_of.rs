use crate::rules;

pub fn died_subject_of(inner: &rules::EventPattern) -> Option<rules::Condition> {
    match inner {
        rules::EventPattern::Died { subject } => Some((***subject).clone()),
        rules::EventPattern::Provided(provided) => {
            match rules::Rules::delegated_pattern(provided) {
                Some(rules::EventPattern::Died { subject }) => {
                    Some(rules::Condition::from((*subject).clone()))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

// no test_usage necessary
