use crate::rules;

pub fn bind_legality_shape(condition: &rules::Condition) -> rules::Condition {
    fn recursion(condition: &rules::Condition) -> rules::Condition {
        match condition {
            rules::Condition::ArgAmount(_, _) | rules::Condition::Count(_, _) => {
                !rules::Condition::True
            }
            rules::Condition::Of(role, inner) => {
                rules::Condition::Of(*role, Box::new(recursion(inner)))
            }
            rules::Condition::Each(set, inner) => {
                rules::Condition::Each(*set, Box::new(recursion(inner)))
            }
            rules::Condition::AnyPlayer(set, inner) => {
                rules::Condition::AnyPlayer(*set, Box::new(recursion(inner)))
            }
            rules::Condition::All(children) => {
                rules::Condition::All(children.iter().map(recursion).collect())
            }
            rules::Condition::Any(children) => {
                rules::Condition::Any(children.iter().map(recursion).collect())
            }
            rules::Condition::Not(inner) => rules::Condition::Not(Box::new(recursion(inner))),
            _ => condition.clone(),
        }
    }
    recursion(condition)
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;

    use super::bind_legality_shape;

    #[test]
    fn test_usage() {
        assert_eq!(
            bind_legality_shape(&rules::Condition::True),
            rules::Condition::True
        );
        let count = rules::count(events::DeclareAttackers::ATTACKERS).is(rules::Value(1).or_less());
        assert_eq!(bind_legality_shape(&count), !rules::Condition::True);
        let nested = rules::Condition::All(vec![rules::Condition::True, count]);
        assert_eq!(
            bind_legality_shape(&nested),
            rules::Condition::All(vec![rules::Condition::True, !rules::Condition::True])
        );
    }
}
