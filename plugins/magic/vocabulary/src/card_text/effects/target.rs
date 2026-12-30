use crate::logic;

#[must_use]
pub fn target(count: u32, filter: impl Into<logic::Filter>) -> logic::Target {
    logic::Target {
        min: count,
        count,
        filter: filter.into(),
        when: None,
    }
}
