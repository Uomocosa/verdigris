use crate::rules;

pub fn cast_caster_of(inner: &rules::EventPattern) -> Option<rules::Players> {
    match inner {
        rules::EventPattern::Cast { caster } => Some(*caster),
        rules::EventPattern::Provided(provided) => {
            match rules::Rules::delegated_pattern(provided) {
                Some(rules::EventPattern::Cast { caster }) => Some(caster),
                _ => None,
            }
        }
        _ => None,
    }
}

// no test_usage necessary
