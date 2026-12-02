use crate::card_text;
use crate::logic;
use crate::terms;

/// How a "can't" restriction describes the other role of the event it forbids.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RestrictionFilter {
    OpponentControls,
    Matching(logic::Filter),
}

impl From<logic::Filter> for RestrictionFilter {
    fn from(filter: logic::Filter) -> Self {
        Self::Matching(filter)
    }
}

impl RestrictionFilter {
    /// The condition to forbid, asked of the event's subject and other role.
    #[must_use]
    pub fn condition(&self, subject: terms::ArgId, other: terms::ArgId) -> logic::Condition {
        match self {
            Self::OpponentControls => {
                !((card_text::points_to::<terms::Controller>(other.controller())
                    | card_text::is(other.controller()))
                .of(subject))
            }
            Self::Matching(filter) => filter.clone().of(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::keywords;
    use crate::terms;

    use super::RestrictionFilter;

    #[test]
    fn test_usage() {
        let filter = RestrictionFilter::from(
            card_text::creature()
                & (card_text::with(keywords::flying()) | card_text::with(keywords::reach())),
        );
        assert_eq!(
            filter.condition(
                events::DeclareBlocker::ATTACKER,
                events::DeclareBlocker::BLOCKER
            ),
            (card_text::creature()
                & (card_text::with(keywords::flying()) | card_text::with(keywords::reach())))
            .of(events::DeclareBlocker::BLOCKER)
        );
        assert_eq!(
            RestrictionFilter::OpponentControls.condition(
                events::BecomeTarget::TARGET,
                events::BecomeTarget::SPELL_OR_ABILITY
            ),
            !(card_text::points_to::<terms::Controller>(
                events::BecomeTarget::SPELL_OR_ABILITY.controller(),
            ) | card_text::is(events::BecomeTarget::SPELL_OR_ABILITY.controller()))
            .of(events::BecomeTarget::TARGET)
        );
        let matching = RestrictionFilter::from(
            card_text::creature() & (card_text::artifact() | card_text::black()),
        );
        assert_eq!(
            matching.condition(
                events::DeclareBlocker::ATTACKER,
                events::DeclareBlocker::BLOCKER
            ),
            (card_text::creature() & (card_text::artifact() | card_text::black()))
                .of(events::DeclareBlocker::BLOCKER)
        );
        let intimidating = RestrictionFilter::from(
            card_text::creature()
                & (card_text::artifact()
                    | card_text::sharing_a_color_with(events::DeclareBlocker::ATTACKER)),
        );
        assert_eq!(
            intimidating.condition(
                events::DeclareBlocker::ATTACKER,
                events::DeclareBlocker::BLOCKER
            ),
            (card_text::creature()
                & (card_text::artifact()
                    | card_text::sharing_a_color_with(events::DeclareBlocker::ATTACKER)))
            .of(events::DeclareBlocker::BLOCKER)
        );
    }
}
