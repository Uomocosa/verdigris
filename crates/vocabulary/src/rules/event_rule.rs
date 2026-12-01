use crate::rules;
use crate::rules::traits::event::Event;

/// A rule change on an event, waiting for the condition it forbids.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventRule {
    pub(crate) event: rules::EventId,
    pub(crate) holder: rules::ArgRef,
}

#[rustfmt::skip]
impl EventRule {
    #[must_use]
    pub fn new<E: Event>(holder: rules::ArgId) -> Self {
        Self { event: E::ID, holder: holder.into() }
    }

    #[must_use]
    pub const fn forbid(self, condition: rules::Condition) -> rules::ForbiddenEventRule {
        rules::ForbiddenEventRule { event: self.event, holder: self.holder, condition }
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::keywords;
    use crate::rules;
    use crate::rules::traits::event::Event;

    use super::EventRule;

    #[test]
    fn test_usage() {
        let rule = EventRule::new::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER);
        assert_eq!(rule.event, events::DeclareBlocker::ID);
        assert_eq!(rule.holder, events::DeclareBlocker::ATTACKER.into());
        let flying = keywords::KeywordId("702.9/flying");
        let condition = rules::has_keyword(flying).of(events::DeclareBlocker::BLOCKER);
        let forbidden = rule.forbid(condition.clone());
        assert_eq!(forbidden.event, events::DeclareBlocker::ID);
        assert_eq!(forbidden.condition, condition);
    }
}
