#[path = "__basic__/mod.rs"]
mod basic;
mod board_motion;

pub use basic::{
    FLIGHT_MAX_TOTAL_MS, FLIGHT_MS, FLIGHT_STAGGER_MS, FlightMotion, LIFE_MS, LifeMotion,
    PULSE_MIN_STRENGTH, PULSE_MS, PULSE_STEPS, PlacedCard, SLIDE_MS, SlideMotion, TAP_MS,
    TapMotion, ZoneKind,
};
pub use board_motion::BoardMotion;
