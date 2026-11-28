use crate::rules;

pub fn count(pattern: rules::EventPattern) -> rules::EventPattern {
    rules::EventPattern::Count {
        of: Box::new(pattern),
        comparison: rules::Comparison::OrMore(1),
    }
}

#[cfg(test)]
mod tests {
    use crate::rules;

    use super::count;

    #[test]
    fn test_usage() {
        assert_eq!(
            count(rules::cast_by(rules::PLAYER)),
            rules::EventPattern::Count {
                of: Box::new(rules::EventPattern::Cast {
                    caster: rules::Players::All
                }),
                comparison: rules::Comparison::OrMore(1),
            }
        );
    }
}
