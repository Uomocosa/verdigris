use crate::BoardView;

pub fn begin_motion_if_pending(view: &mut BoardView) {
    if view.clock.motion_pending && !view.motion.is_empty() {
        view.clock.motion_start_us = Some(view.now_us());
        view.clock.motion_pending = false;
    }
}

// no test_usage necessary
