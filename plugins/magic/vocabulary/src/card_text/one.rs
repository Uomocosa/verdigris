use crate::logic;
use crate::terms;

#[must_use]
pub fn one(filter: impl Into<logic::Filter>) -> terms::Selection {
    terms::Selection {
        count: terms::Amount::Fixed(1),
        minimum: 1,
        filter: filter.into(),
        total_power: None,
    }
}
