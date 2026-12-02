use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::logic::event::Event;
use crate::terms;

/// A rule written about one argument of one game event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventRule {
    pub(crate) event: terms::EventId,
    pub(crate) holder: terms::ArgRef,
}

/// A forbidden condition on one argument of one game event, awaiting a restriction id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ForbiddenEventRule {
    pub(crate) event: terms::EventId,
    pub(crate) holder: terms::ArgRef,
    pub(crate) condition: logic::Condition,
}

impl EventRule {
    #[must_use]
    pub fn new<E: Event>(holder: terms::ArgId) -> Self {
        Self {
            event: E::ID,
            holder: holder.into(),
        }
    }
}

#[atomic_delegates]
impl EventRule {
    #[must_use]
    pub const fn forbid(self, condition: logic::Condition) -> ForbiddenEventRule {}
}

impl ForbiddenEventRule {
    #[must_use]
    pub fn citing(self, id: logic::RestrictionId) -> terms::Modification {
        let Self {
            event,
            holder,
            condition,
        } = self;
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Event(event),
            change: terms::Change::Restrict {
                holder,
                restriction: id.restriction(!condition),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use super::EventRule;

    #[test]
    fn test_usage() {
        let rule = EventRule::new::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER);
        assert_eq!(rule.event, events::DeclareBlocker::ID);
        assert_eq!(rule.holder, events::DeclareBlocker::ATTACKER.into());
        let flying = terms::KeywordId("702.9/flying");
        let condition = card_text::has_keyword(flying).of(events::DeclareBlocker::BLOCKER);
        let forbidden = rule.forbid(condition.clone());
        assert_eq!(forbidden.event, events::DeclareBlocker::ID);
        assert_eq!(forbidden.condition, condition);
    }

    #[test]
    fn citing_names_the_restriction_on_the_event_argument() {
        let rule = super::ForbiddenEventRule {
            event: events::Attack::ID,
            holder: events::Attack::ATTACKER.into(),
            condition: logic::Condition::True,
        };
        let id = logic::RestrictionId::rule("702.3b/defender");
        assert_eq!(
            rule.citing(id),
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Attack>(),
                change: terms::Change::Restrict {
                    holder: events::Attack::ATTACKER.into(),
                    restriction: id.restriction(!logic::Condition::True),
                },
            })
        );
    }
}
