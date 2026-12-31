use crate::BoardLayout;
use crate::layout;

pub fn damage_stepper_rect(layout: &BoardLayout, receiver: layout::Rect) -> layout::Rect {
    let width = layout::DAMAGE_STEPPER_WIDTH * layout.scale;
    let height = layout::DAMAGE_STEPPER_HEIGHT * layout.scale;
    let centre_x = receiver.width.mul_add(0.5, receiver.x);
    let mut y = layout::DAMAGE_STEPPER_GAP.mul_add(-layout.scale, receiver.y - height);
    if y < 4.0 {
        y = layout::DAMAGE_STEPPER_GAP.mul_add(layout.scale, receiver.y + receiver.height);
    }
    layout::Rect {
        x: width.mul_add(-0.5, centre_x),
        y,
        width,
        height,
    }
}

// no test_usage necessary
