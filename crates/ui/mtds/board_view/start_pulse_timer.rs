use std::time::Duration;

use gpui::{App, Context};

use crate::BoardView;
use crate::PULSE_STEP_MS;

pub fn start_pulse_timer(view: &mut BoardView, cx: &Context<BoardView>) {
    if view.clock.pulse_timer_running || view.clock.virtual_us.is_some() {
        return;
    }
    view.clock.pulse_timer_running = true;
    let step_ms = u64::from(PULSE_STEP_MS);
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(Duration::from_millis(step_ms)).await;
            let still = cx.update(|app: &mut App| {
                this.update(app, |view, view_cx| {
                    let still =
                        view.snapshot.priority_player.is_some() && view.clock.virtual_us.is_none();
                    if still {
                        view_cx.notify();
                    } else {
                        view.clock.pulse_timer_running = false;
                    }
                    still
                })
                .unwrap_or(false)
            });
            if !still {
                break;
            }
        }
    })
    .detach();
}

// no test_usage necessary
