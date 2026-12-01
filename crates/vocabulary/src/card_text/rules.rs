use crate::terms::EventTemplate;
use crate::terms::Then;

#[must_use]
pub const fn may(then: EventTemplate) -> Then {
    Then::May(then)
}
