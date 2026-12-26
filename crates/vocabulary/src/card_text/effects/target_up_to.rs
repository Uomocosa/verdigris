use crate::logic;

#[must_use]
pub fn target_up_to(count: u32, filter: impl Into<logic::Filter>) -> logic::Target {
    logic::Target {
        min: 0,
        count,
        filter: filter.into(),
        when: None,
    }
}
