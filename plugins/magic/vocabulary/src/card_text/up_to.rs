use crate::logic;
use crate::terms;

#[must_use]
pub fn up_to(count: u32, filter: impl Into<logic::Filter>) -> terms::Selection {
    terms::Selection {
        count: terms::Amount::Fixed(count),
        minimum: 0,
        filter: filter.into(),
        total_power: None,
    }
}
