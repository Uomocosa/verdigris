use crate::BoardLayout;
use crate::layout;

#[must_use]
pub fn concede_rect(layout: &BoardLayout) -> layout::Rect {
    let new_game = layout.new_game_button_rect();
    layout::Rect {
        x: new_game.x,
        y: 8.0f32.mul_add(layout.scale, new_game.y + new_game.height),
        width: new_game.width,
        height: new_game.height,
    }
}

// no test_usage necessary
