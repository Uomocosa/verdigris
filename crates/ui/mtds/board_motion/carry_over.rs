use crate::BoardSnapshot;
use crate::layout;
use crate::{BoardMotion, LifeMotion};

pub fn carry_over(
    state: &BoardMotion,
    result: &mut BoardMotion,
    new: &BoardSnapshot,
    layout: &layout::BoardLayout,
) {
    let fresh_origins: Vec<_> =
        result.flights.iter().map(|flight| flight.to_card.origin_entity).collect();
    let fresh_tap_origins: Vec<_> =
        result.taps.iter().map(|tap| tap.to_card.origin_entity).collect();
    let fresh_slide_origins: Vec<_> =
        result.slides.iter().map(|slide| slide.card.origin_entity).collect();
    let new_origins: Vec<_> =
        BoardMotion::placements(new, layout).iter().map(|place| place.card.origin_entity).collect();
    let still_flying = |origin: bevy::prelude::Entity| {
        new_origins.contains(&origin)
            && !fresh_origins.contains(&origin)
            && !fresh_tap_origins.contains(&origin)
            && !fresh_slide_origins.contains(&origin)
    };
    for flight in &state.flights {
        if still_flying(flight.to_card.origin_entity) {
            result.flights.push(flight.clone());
        }
    }
    for tap in &state.taps {
        if still_flying(tap.to_card.origin_entity) {
            result.taps.push(tap.clone());
        }
    }
    for slide in &state.slides {
        if still_flying(slide.card.origin_entity) {
            result.slides.push(slide.clone());
        }
    }
    for motion in &state.life {
        if !result.life.iter().any(|fresh_motion| fresh_motion.player == motion.player) {
            result.life.push(LifeMotion {
                delay_ms: motion.delay_ms,
                ..*motion
            });
        }
    }
}

// no test_usage necessary
