use std::cell::Cell;

use gpui::{App, Modifiers, MouseMoveEvent, Pixels, PlatformInput, Point, Window, px};

use crate::layout;
use crate::views;

thread_local! {
    static FRAME: Cell<usize> = const { Cell::new(0) };
    static PATH: Cell<HoverPath> = const { Cell::new(HoverPath::FanSweep) };
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HoverPath {
    FanSweep,
    FieldHover,
}

pub struct PreviewPointer;

impl PreviewPointer {
    pub fn reset_fan_sweep() {
        PATH.with(|stored| stored.set(HoverPath::FanSweep));
        FRAME.with(|stored| stored.set(0));
    }

    pub fn reset_field_hover() {
        PATH.with(|stored| stored.set(HoverPath::FieldHover));
        FRAME.with(|stored| stored.set(0));
    }

    #[must_use]
    pub fn path_at(frame: usize) -> Point<Pixels> {
        match PATH.with(Cell::get) {
            HoverPath::FanSweep => Self::fan_point(frame),
            HoverPath::FieldHover => Self::field_point(frame),
        }
    }

    pub fn apply(window: &mut Window, cx: &mut App) {
        let frame = FRAME.with(|stored| {
            let frame = stored.get();
            stored.set(frame.saturating_add(1));
            frame
        });
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: Self::path_at(frame),
                pressed_button: None,
                modifiers: Modifiers::default(),
            }),
            cx,
        );
        window.refresh();
    }
}

impl PreviewPointer {
    pub(crate) fn fan_first_centre() -> f32 {
        let stride = views::HandFan::stride(7, layout::HAND_FAN_WIDTH);
        let fan_origin = (layout::HAND_FAN_WIDTH
            - stride.mul_add(
                views::HandFan::scalar_count(6),
                views::HAND_CARD_HEIGHT * views::CARD_ASPECT,
            ))
            * 0.5;
        (views::HAND_CARD_HEIGHT * views::CARD_ASPECT).mul_add(
            0.5,
            (1280.0 - layout::HAND_FAN_WIDTH).mul_add(0.5, fan_origin),
        )
    }

    pub(crate) fn fan_frame_point(first_centre: f32, progress: f32) -> Point<Pixels> {
        let stride = views::HandFan::stride(7, layout::HAND_FAN_WIDTH);
        let span = stride * views::HandFan::scalar_count(6);
        Point {
            x: px(span.mul_add(progress, first_centre)),
            y: px(200.0),
        }
    }

    pub(crate) fn fan_point(frame: usize) -> Point<Pixels> {
        let first_centre = Self::fan_first_centre();
        if frame <= 30 {
            let progress =
                (f32::from(u16::try_from(frame).unwrap_or(u16::MAX)) / 23.0).clamp(0.0, 1.0);
            Self::fan_frame_point(first_centre, progress)
        } else {
            let exited =
                f32::from(u16::try_from(frame.saturating_sub(30)).unwrap_or(u16::MAX)) / 8.0;
            let last = Self::fan_frame_point(first_centre, 1.0);
            Point {
                x: last.x,
                y: px(f32::mul_add(
                    -180.0,
                    exited.clamp(0.0, 1.0),
                    f32::from(last.y),
                )),
            }
        }
    }

    pub(crate) fn field_point(frame: usize) -> Point<Pixels> {
        let step = f32::from(u16::try_from(frame).unwrap_or(u16::MAX));
        Point {
            x: px(600.0),
            y: px(f32::mul_add(step, 6.0, 390.0).min(540.0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PreviewPointer;

    #[test]
    fn test_usage() {
        PreviewPointer::reset_fan_sweep();
        let first = PreviewPointer::path_at(0);
        let last = PreviewPointer::path_at(23);
        assert!(first.x < last.x);
        assert_eq!(first.y, last.y);
        let off_fan = PreviewPointer::path_at(40);
        assert!(off_fan.y < last.y);
        PreviewPointer::reset_field_hover();
        let top = PreviewPointer::path_at(0);
        let bottom = PreviewPointer::path_at(30);
        assert_eq!(top.x, bottom.x);
        assert!(top.y < bottom.y);
    }
}
