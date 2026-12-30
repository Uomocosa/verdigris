use bevy::prelude::Entity;

use crate::{BoardLayout, BoardView, LifeMotion};

pub fn expire_motion(
    view: &mut BoardView,
    width: f32,
    height: f32,
) -> ([Vec<Entity>; 2], [Option<LifeMotion>; 2], u32, u32) {
    let layout = BoardLayout::from_viewport(width, height);
    view.last_layout = layout;
    let now = view.now_us();
    let priority = view.snapshot.priority_player;
    if view.clock.pulse_player != priority {
        view.clock.pulse_player = priority;
        view.clock.pulse_start_us = now;
    }
    let pulse_elapsed = if priority.is_some() {
        u32::try_from(now.saturating_sub(view.clock.pulse_start_us) / 1000).unwrap_or(u32::MAX)
    } else {
        0
    };
    if !view.motion.is_empty() {
        let resized = (view.motion_layout.viewport_width - width).abs() > 0.5
            || (view.motion_layout.viewport_height - height).abs() > 0.5;
        let elapsed = view.motion_elapsed_ms();
        if resized || elapsed > view.motion.total_ms().saturating_add(500) {
            view.clear_motion();
        }
    }
    let life_elapsed = view.motion_elapsed_ms();
    let hidden = [view.motion.hidden_for(0), view.motion.hidden_for(1)];
    let life = [
        view.motion.life_for(view.snapshot.players[0].id),
        view.motion.life_for(view.snapshot.players[1].id),
    ];
    (hidden, life, pulse_elapsed, life_elapsed)
}

// no test_usage necessary
