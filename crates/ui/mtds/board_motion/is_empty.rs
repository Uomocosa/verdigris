use crate::BoardMotion;

#[must_use]
pub const fn is_empty(state: &BoardMotion) -> bool {
    state.flights.is_empty()
        && state.taps.is_empty()
        && state.slides.is_empty()
        && state.life.is_empty()
}

// no test_usage necessary
