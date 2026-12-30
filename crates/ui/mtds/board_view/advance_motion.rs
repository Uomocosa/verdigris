use crate::BoardMotion;
use crate::{BoardSnapshot, BoardView};

pub fn advance_motion(view: &mut BoardView, next: &BoardSnapshot) {
    let layout = view.last_layout.clone();
    let mut merged = view.last_places.clone();
    for place in BoardMotion::placements(&view.snapshot, &layout) {
        merged.retain(|seen| seen.card.origin_entity != place.card.origin_entity);
        merged.push(place);
    }
    let now = std::time::Instant::now();
    let (motion, started) = match view.motion_start {
        Some(start) if !view.motion.is_empty() => {
            let elapsed = u32::try_from(start.elapsed().as_millis()).unwrap_or(u32::MAX);
            let total = view.motion.total_ms();
            if elapsed <= total.saturating_add(500) {
                (
                    view.motion.retarget(&merged, &view.snapshot, next, &layout, elapsed),
                    start,
                )
            } else {
                (
                    BoardMotion::from_places(&merged, &view.snapshot, next, &layout),
                    now,
                )
            }
        }
        _ => (
            BoardMotion::from_places(&merged, &view.snapshot, next, &layout),
            now,
        ),
    };
    view.last_places = merged;
    for place in BoardMotion::placements(next, &layout) {
        view.last_places.retain(|seen| seen.card.origin_entity != place.card.origin_entity);
        view.last_places.push(place);
    }
    if motion.is_empty() {
        view.motion = motion;
        view.motion_start = None;
    } else {
        view.motion = motion;
        view.motion_start = Some(started);
        view.motion_layout = layout;
    }
}

// no test_usage necessary
