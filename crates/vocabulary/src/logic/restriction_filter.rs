use crate::card_text;
use crate::logic;
use crate::terms;

/// How a "can't" restriction describes the other role of the event it forbids.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RestrictionFilter {
    /// “Spells or abilities your opponents control”: the other role is controlled by an
    /// opponent of the restricted object's controller (702.11b). Anchored on the subject:
    /// `controlled_by(OPPONENT)` asked of the other role does not say whose opponents, and
    /// in a `BecomeTarget` restriction the caster is the only anchor the event carries.
    OpponentControls,
    Matching(logic::Filter),
    /// Spells with the stated quality and abilities from a source with it (702.16b, 113.7).
    Quality(logic::Filter),
    /// 702.11d: both filters must hold ("[quality] spells your opponents control or abilities
    /// your opponents control from [quality] sources").
    Both(Box<Self>, Box<Self>),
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
            Self::Matching(filter) => filter.clone().of(other).substitute_this(subject),
            Self::Quality(quality) => {
                (**quality).clone().substitute_this(subject).of(terms::ArgRef::SourceOf(other))
            }
            Self::Both(first, second) => {
                first.condition(subject, other) & second.condition(subject, other)
            }
        }
    }
}

#[rustfmt::skip]
impl RestrictionFilter {
    /// 702.11d: require both this filter and the stated quality.
    #[must_use]
    pub fn with(self, quality: impl Into<logic::Filter>) -> Self { Self::Both(Box::new(self), Box::new(Self::Quality(quality.into()))) }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;
    use crate::constants::COLOR;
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
                & (card_text::artifact() | card_text::sharing_a(COLOR).with(THIS)),
        );
        assert_eq!(
            intimidating.condition(
                events::DeclareBlocker::ATTACKER,
                events::DeclareBlocker::BLOCKER
            ),
            (card_text::creature()
                & (card_text::artifact()
                    | card_text::sharing_a(COLOR).with(events::DeclareBlocker::ATTACKER)))
            .of(events::DeclareBlocker::BLOCKER)
        );
        let quality = RestrictionFilter::Quality(card_text::black());
        assert_eq!(
            quality.condition(
                events::BecomeTarget::TARGET,
                events::BecomeTarget::TARGETED_BY
            ),
            card_text::black().of(terms::ArgRef::SourceOf(events::BecomeTarget::TARGETED_BY))
        );
        assert_eq!(
            RestrictionFilter::OpponentControls.condition(
                events::BecomeTarget::TARGET,
                events::BecomeTarget::TARGETED_BY
            ),
            !(card_text::points_to::<terms::Controller>(
                events::BecomeTarget::TARGETED_BY.controller(),
            ) | card_text::is(events::BecomeTarget::TARGETED_BY.controller()))
            .of(events::BecomeTarget::TARGET)
        );
        let compound = RestrictionFilter::OpponentControls.with(card_text::black());
        assert_eq!(
            compound.condition(
                events::BecomeTarget::TARGET,
                events::BecomeTarget::TARGETED_BY
            ),
            RestrictionFilter::OpponentControls.condition(
                events::BecomeTarget::TARGET,
                events::BecomeTarget::TARGETED_BY
            ) & card_text::black().of(terms::ArgRef::SourceOf(events::BecomeTarget::TARGETED_BY))
        );
    }
}
