use crate::layout;

const MARKS_ABOVE_TURN_TEXT: f32 = 30.0;
const PORTRAIT_MARKS_ABOVE_TURN_TEXT: f32 = 32.0;
const MARK_LIT_SIZE: f32 = 24.0;

pub fn marks_rect(
    turn_rect: layout::Rect,
    scale: f32,
    orientation: layout::Orientation,
) -> layout::Rect {
    let above = match orientation {
        layout::Orientation::Portrait => PORTRAIT_MARKS_ABOVE_TURN_TEXT,
        layout::Orientation::Landscape => MARKS_ABOVE_TURN_TEXT,
    };
    layout::Rect {
        x: turn_rect.x,
        y: above.mul_add(-scale, turn_rect.y),
        width: turn_rect.width,
        height: MARK_LIT_SIZE * scale,
    }
}

#[cfg(test)]
mod tests {
    use crate::layout;

    use super::marks_rect;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let rect = marks_rect(layout.turn_text_rect(), layout.scale, layout.orientation);
        assert_eq!((rect.x, rect.y, rect.width), (1062.0, 586.0, 194.0));
        let portrait = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let portrait_rect = marks_rect(
            portrait.turn_text_rect(),
            portrait.scale,
            portrait.orientation,
        );
        assert_eq!(
            (portrait_rect.x, portrait_rect.width),
            (portrait.turn_text_rect().x, portrait.turn_text_rect().width)
        );
        assert_eq!(
            portrait_rect.y,
            32.0_f32.mul_add(-portrait.scale, portrait.turn_text_rect().y)
        );
    }
}
