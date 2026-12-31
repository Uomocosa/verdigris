use crate::BoardMotion;
use crate::{BoardView, View};

pub fn advance_motion(view: &mut BoardView, next: &View) {
    let layout = view.last_layout.clone();
    let mut merged = view.last_places.clone();
    for place in BoardMotion::placements(&view.view, &layout) {
        merged.retain(|seen| seen.card.origin_id != place.card.origin_id);
        merged.push(place);
    }
    let active = view.clock.motion_start_us.is_some() && !view.motion.is_empty();
    let elapsed = view.motion_elapsed_ms();
    let fresh_enough = elapsed <= view.motion.total_ms().saturating_add(500);
    let motion = if active && fresh_enough {
        view.motion.retarget(&merged, &view.view, next, &layout, elapsed)
    } else {
        BoardMotion::from_places(&merged, &view.view, next, &layout)
    };
    view.last_places = merged;
    for place in BoardMotion::placements(next, &layout) {
        view.last_places.retain(|seen| seen.card.origin_id != place.card.origin_id);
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
