use crate::BoardLayout;
use crate::layout;

pub fn damage_stepper_rect(
    layout: &BoardLayout,
    receiver: layout::Rect,
    is_player: bool,
) -> layout::Rect {
    let width = layout::DAMAGE_STEPPER_WIDTH * layout.scale;
    let height = layout::DAMAGE_STEPPER_HEIGHT * layout.scale;
    let y = height.mul_add(-0.5, receiver.height.mul_add(0.5, receiver.y));
    let x = if is_player {
        layout::DAMAGE_STEPPER_PLAYER_GAP.mul_add(layout.scale, receiver.x + receiver.width)
    } else {
        width.mul_add(-0.5, receiver.width.mul_add(0.5, receiver.x))
    };
    layout::Rect {
        x,
        y,
        width,
        height,
    }
}

// no test_usage necessary
