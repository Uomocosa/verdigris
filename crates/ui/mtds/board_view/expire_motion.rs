use crate::{BoardLayout, BoardView};

pub fn expire_motion(
    view: &mut BoardView,
    width: f32,
    height: f32,
) -> ([Vec<bevy::prelude::Entity>; 2], [Option<i32>; 2]) {
    let layout = BoardLayout::from_viewport(width, height);
    view.last_layout = layout;
    if let Some(start) = view.motion_start {
        let elapsed = u32::try_from(start.elapsed().as_millis()).unwrap_or(u32::MAX);
        let resized = (view.motion_layout.viewport_width - width).abs() > 0.5
            || (view.motion_layout.viewport_height - height).abs() > 0.5;
        if resized || elapsed > view.motion.total_ms().saturating_add(500) {
            view.clear_motion();
        }
    }
    let hidden = [view.motion.hidden_for(0), view.motion.hidden_for(1)];
    let life_from = [
        view.motion.life_from(view.snapshot.players[0].id),
        view.motion.life_from(view.snapshot.players[1].id),
    ];
    (hidden, life_from)
}

// no test_usage necessary
