use crate::logic;
use crate::terms;

/// “any number of” cards matching a filter, chosen by a player (608.2d). The count is the
/// number the player picks, which the entering choice of 702.38a reads back as `ChosenAsEnters`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct AnyNumberOf {
    pub filter: logic::Filter,
}

impl AnyNumberOf {
    /// Crew (702.122a) and saddle (702.171a) tap any number of other untapped
    /// creatures you control with total power N or greater, as a `Selection` for
    /// `tap(..)`.
    /// Any number may be chosen, so the count is no fixed amount and the minimum
    /// is 0; the total-power bound is the requirement. Written with `at_least(N)`:
    /// a greater-than comparison reads as its bound + 1 and an exactly comparison
    /// as its bound (107.1b: a negative bound counts as zero); any other
    /// comparison names no bound.
    #[must_use]
    pub fn with_total_power(self, at_least: impl Into<logic::Comparison>) -> terms::Selection {
        let bound = match at_least.into() {
            logic::Comparison::OrMore(bound) | logic::Comparison::Exactly(bound) => bound,
            logic::Comparison::GreaterThan(bound) => bound.saturating_add(1),
            _ => 0,
        };
        terms::Selection {
            count: terms::Amount::Fixed(0),
            minimum: 0,
            filter: self.filter,
            total_power: Some(terms::TotalPower(u32::try_from(bound).unwrap_or(0))),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use super::AnyNumberOf;

    #[test]
    fn test_usage() {
        let any = AnyNumberOf {
            filter: card_text::card(),
        };
        assert_eq!(
            any,
            terms::AnyNumberOf {
                filter: card_text::card()
            }
        );
        let any = AnyNumberOf {
            filter: card_text::card(),
        };
        let tapped = any.with_total_power(card_text::at_least(3));
        assert_eq!(tapped.total_power, Some(terms::TotalPower(3)));
        assert_eq!(tapped.minimum, 0);
        assert_eq!(tapped.filter, card_text::card());
    }
}
