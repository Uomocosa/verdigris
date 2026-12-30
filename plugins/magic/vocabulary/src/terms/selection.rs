use crate::logic;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// A number of objects chosen from those matching a filter.
pub struct Selection {
    pub count: terms::Amount,
    /// The fewest objects that must be chosen: `count` when fixed, 0 for “up to”
    /// (and for “any number”, whose count is the chooser's, not a fixed amount).
    pub minimum: u32,
    pub filter: logic::Filter,
    /// “with total power N or greater” (702.122a crew, 702.171a saddle): the chosen
    /// objects' total power must reach N. `None` for an ordinary chosen number.
    pub total_power: Option<terms::TotalPower>,
}

impl Selection {
    /// The count when it is fixed (`one(..)`, `n * filter`); `None` when it is read at
    /// resolution, so it cannot be a casting-cost part (whose count is a `u32`).
    #[must_use]
    pub const fn fixed_count(&self) -> Option<u32> {
        match self.count {
            terms::Amount::Fixed(count) => Some(count),
            _ => None,
        }
    }

    /// The minimum when the count is fixed; `None` with it.
    #[must_use]
    pub const fn fixed_minimum(&self) -> Option<u32> {
        match self.count {
            terms::Amount::Fixed(_) => Some(self.minimum),
            _ => None,
        }
    }
}

/// `THIS` as a selection: exactly the source, one object.
impl From<terms::This> for Selection {
    fn from(this: terms::This) -> Self {
        Self {
            count: terms::Amount::Fixed(1),
            minimum: 1,
            filter: logic::Filter::from(this),
            total_power: None,
        }
    }
}

impl std::ops::Mul<logic::Filter> for terms::KeywordAmount {
    type Output = Selection;

    fn mul(self, filter: logic::Filter) -> Selection {
        let count: terms::Amount = self.into();
        let minimum = match count {
            terms::Amount::Fixed(fixed) => fixed,
            _ => 0,
        };
        Selection {
            count,
            minimum,
            filter,
            total_power: None,
        }
    }
}

/// `N * permanent()` as written in a keyword (702.86a annihilator: “defending player
/// sacrifices N permanents”): the chosen number of objects matching the filter.
impl std::ops::Mul<logic::Filter> for i32 {
    type Output = Selection;

    fn mul(self, filter: logic::Filter) -> Selection {
        let count: terms::Amount = self.into();
        let minimum = match count {
            terms::Amount::Fixed(fixed) => fixed,
            _ => 0,
        };
        Selection {
            count,
            minimum,
            filter,
            total_power: None,
        }
    }
}

impl std::ops::Mul<logic::Filter> for terms::Amount {
    type Output = Selection;

    fn mul(self, filter: logic::Filter) -> Selection {
        let minimum = match self {
            Self::Fixed(fixed) => fixed,
            _ => 0,
        };
        Selection {
            count: self,
            minimum,
            filter,
            total_power: None,
        }
    }
}
