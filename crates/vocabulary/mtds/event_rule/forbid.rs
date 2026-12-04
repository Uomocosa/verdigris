use crate::logic;

pub const fn forbid(
    rule: logic::EventRule,
    condition: logic::Condition,
) -> logic::ForbiddenEventRule {
    logic::ForbiddenEventRule {
        event: rule.event,
        holder: rule.holder,
        condition,
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;

    use super::forbid;

    #[test]
    fn test_usage() {
        let rule =
            logic::EventRule::new::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER);
        let condition = logic::Condition::True;
        let forbidden = forbid(rule, condition.clone());
        assert_eq!(forbidden.event, events::DeclareBlocker::ID);
        assert_eq!(forbidden.condition, condition);
    }
}
