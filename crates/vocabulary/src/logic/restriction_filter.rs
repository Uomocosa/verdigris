use crate::card_text;
use crate::logic;
use crate::terms;

/// How a "can't" restriction describes the other role of the event it forbids.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RestrictionFilter {
    CreaturesWith(Vec<terms::KeywordId>),
    CreaturesWithout(terms::KeywordId),
    OpponentControls,
    Matching(logic::Filter),
}

impl From<card_text::CreatureFilter> for RestrictionFilter {
    fn from(filter: card_text::CreatureFilter) -> Self {
        let card_text::CreatureFilter { keywords, without } = filter;
        without.map_or(Self::CreaturesWith(keywords), Self::CreaturesWithout)
    }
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
            Self::CreaturesWith(keyword_ids) => logic::Condition::Any(
                keyword_ids.iter().map(|keyword| other.has(*keyword)).collect(),
            ),
            Self::CreaturesWithout(keyword) => !other.has(*keyword),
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
            card_text::creatures().with(keywords::flying().id).or_with(keywords::reach().id),
        );
        assert_eq!(
            filter.condition(
                events::DeclareBlocker::ATTACKER,
                events::DeclareBlocker::BLOCKER
            ),
            events::DeclareBlocker::BLOCKER.has(keywords::flying().id)
                | events::DeclareBlocker::BLOCKER.has(keywords::reach().id)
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
