use crate::logic;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// A number of objects chosen from those matching a filter.
pub struct Selection {
    pub count: terms::Amount,
    pub filter: logic::Filter,
}

impl std::ops::Mul<logic::Filter> for terms::KeywordAmount {
    type Output = Selection;

    fn mul(self, filter: logic::Filter) -> Selection {
        Selection {
            count: self.into(),
            filter,
        }
    }
}

/// `N * permanent()` as written in a keyword (702.86a annihilator: “defending player
/// sacrifices N permanents”): the chosen number of objects matching the filter.
impl std::ops::Mul<logic::Filter> for i32 {
    type Output = Selection;

    fn mul(self, filter: logic::Filter) -> Selection {
        Selection {
            count: self.into(),
            filter,
        }
    }
}

impl std::ops::Mul<logic::Filter> for terms::Amount {
    type Output = Selection;

    fn mul(self, filter: logic::Filter) -> Selection {
        Selection {
            count: self,
            filter,
        }
    }
}
