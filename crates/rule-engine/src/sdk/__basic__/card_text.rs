use crate::sdk;

#[must_use]
pub fn put(objects: impl Into<sdk::PutObjects>) -> sdk::Put {
    sdk::Put(objects.into())
}

#[must_use]
pub const fn top(count: u32) -> sdk::Top {
    sdk::Top(count)
}

#[must_use]
pub const fn choose(count: u32) -> sdk::Question {
    sdk::Question::choose(count)
}
