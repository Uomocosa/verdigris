use crate::terms;

#[must_use]
pub const fn may(then: terms::EventTemplate) -> terms::Then {
    terms::Then::May(then)
}
