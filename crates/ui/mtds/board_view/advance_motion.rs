use crate::BoardMotion;
use crate::{BoardSnapshot, BoardView};

pub fn advance_motion(view: &mut BoardView, next: &BoardSnapshot) {
    let layout = view.last_layout.clone();
    let mut merged = view.last_places.clone();
    for place in BoardMotion::placements(&view.snapshot, &layout) {
        merged.retain(|seen| seen.card.origin_entity != place.card.origin_entity);
        merged.push(place);
    }
    let active = view.clock.motion_start_us.is_some() && !view.motion.is_empty();
    let elapsed = view.motion_elapsed_ms();
    let fresh_enough = elapsed <= view.motion.total_ms().saturating_add(500);
    let motion = if active && fresh_enough {
        view.motion.retarget(&merged, &view.snapshot, next, &layout, elapsed)
    } else {
        BoardMotion::from_places(&merged, &view.snapshot, next, &layout)
    };
    view.last_places = merged;
    for place in BoardMotion::placements(next, &layout) {
        view.last_places.retain(|seen| seen.card.origin_entity != place.card.origin_entity);
        view.last_places.push(place);
    }
    if motion.is_empty() {
        view.motion = motion;
        view.clock.motion_start_us = None;
        view.clock.motion_pending = false;
    } else if active && fresh_enough {
        view.motion = motion;
        view.motion_layout = layout;
    } else {
        view.motion = motion;
        view.clock.motion_start_us = None;
        view.clock.motion_pending = true;
        view.motion_layout = layout;
    }
}

// no test_usage necessary
