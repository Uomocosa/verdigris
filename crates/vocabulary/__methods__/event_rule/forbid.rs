use crate::rules;

pub const fn forbid(
    rule: rules::EventRule,
    condition: rules::Condition,
) -> rules::ForbiddenEventRule {
    rules::ForbiddenEventRule {
        event: rule.event,
        holder: rule.holder,
        condition,
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;
    use crate::rules::traits::event::Event;

    use super::forbid;

    #[test]
    fn test_usage() {
        let rule =
            rules::EventRule::new::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER);
        let condition = rules::Condition::True;
        let forbidden = forbid(rule, condition.clone());
        assert_eq!(forbidden.event, events::DeclareBlocker::ID);
        assert_eq!(forbidden.condition, condition);
    }
}
