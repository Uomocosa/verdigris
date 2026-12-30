use crate::logic;

#[must_use]
pub const fn top(count: u32) -> logic::Top {
    logic::Top(count)
}
