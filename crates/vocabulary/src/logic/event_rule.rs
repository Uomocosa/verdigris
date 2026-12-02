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
    use crate::THIS;
    use crate::card_text;
    use crate::card_text::{
        attack, block, blocked, creature, destroyed, spells_or_abilities, targeted, with,
    };
    use crate::events;
    use crate::keywords;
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

        let built = THIS.cant(attack()).per(keywords::defender::CANT_ATTACK);
        let written = THIS
            .as_::<events::Attack>(events::Attack::ATTACKER)
            .forbid(card_text::always())
            .citing(keywords::defender::CANT_ATTACK);
        assert_eq!(built, written);

        let built = THIS.cant_be(destroyed()).per(keywords::indestructible::CANT_BE_DESTROYED);
        let written = THIS
            .as_::<events::Destroy>(events::Destroy::PERMANENT)
            .forbid(card_text::always())
            .citing(keywords::indestructible::CANT_BE_DESTROYED);
        assert_eq!(built, written);

        let built = THIS.cant_be(targeted()).per(keywords::shroud::CANT_BE_TARGETED);
        let written = THIS
            .as_::<events::BecomeTarget>(events::BecomeTarget::TARGET)
            .forbid(card_text::always())
            .citing(keywords::shroud::CANT_BE_TARGETED);
        assert_eq!(built, written);

        let built = THIS
            .cant_be(targeted())
            .by(spells_or_abilities().your_opponents_control())
            .per(keywords::hexproof::CANT_BE_TARGETED);
        let written = THIS
            .as_::<events::BecomeTarget>(events::BecomeTarget::TARGET)
            .forbid(
                !(card_text::points_to::<terms::Controller>(
                    events::BecomeTarget::SPELL_OR_ABILITY.controller(),
                ) | card_text::is(events::BecomeTarget::SPELL_OR_ABILITY.controller()))
                .of(events::BecomeTarget::TARGET),
            )
            .citing(keywords::hexproof::CANT_BE_TARGETED);
        assert_eq!(built, written);

        let built = THIS
            .cant_be(blocked())
            .except_by(creature() & (with(keywords::flying()) | with(keywords::reach())))
            .per(keywords::flying::BLOCKERS);
        let written = THIS
            .as_::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER)
            .forbid(
                !(creature() & (with(keywords::flying()) | with(keywords::reach())))
                    .of(events::DeclareBlocker::BLOCKER),
            )
            .citing(keywords::flying::BLOCKERS);
        assert_eq!(built, written);

        let built = THIS
            .cant_be(blocked())
            .by(creature() & !with(keywords::shadow()))
            .per(keywords::shadow::CANT_BE_BLOCKED_WITHOUT_SHADOW);
        let written = THIS
            .as_::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER)
            .forbid((creature() & !with(keywords::shadow())).of(events::DeclareBlocker::BLOCKER))
            .citing(keywords::shadow::CANT_BE_BLOCKED_WITHOUT_SHADOW);
        assert_eq!(built, written);

        let built = THIS
            .cant(block())
            .by(creature() & !with(keywords::shadow()))
            .per(keywords::shadow::CANT_BLOCK_WITHOUT_SHADOW);
        let written = THIS
            .as_::<events::DeclareBlocker>(events::DeclareBlocker::BLOCKER)
            .forbid((creature() & !with(keywords::shadow())).of(events::DeclareBlocker::ATTACKER))
            .citing(keywords::shadow::CANT_BLOCK_WITHOUT_SHADOW);
        assert_eq!(built, written);
    }
}
