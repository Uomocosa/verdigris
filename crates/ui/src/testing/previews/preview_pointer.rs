use std::cell::Cell;

use gpui::{App, Modifiers, MouseMoveEvent, Pixels, PlatformInput, Point, Window, px};

use crate::layout;
use crate::views;
use crate::{BoardView, View, testing};

thread_local! {
    static FRAME: Cell<usize> = const { Cell::new(0) };
    static PATH: Cell<HoverPath> = const { Cell::new(HoverPath::FanSweep) };
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HoverPath {
    FanSweep,
    FieldHover,
    BoardHandHover,
    BoardPortraitHandHover,
    BoardPortraitCreatureHover,
    BoardPortraitOpponentCreatureHover,
    BoardLandscapeCreatureHover,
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

    pub fn reset_board_hand_hover() {
        PATH.with(|stored| stored.set(HoverPath::BoardHandHover));
        FRAME.with(|stored| stored.set(0));
    }

    pub fn reset_board_portrait_hand_hover() {
        PATH.with(|stored| stored.set(HoverPath::BoardPortraitHandHover));
        FRAME.with(|stored| stored.set(0));
    }

    pub fn reset_board_portrait_creature_hover() {
        PATH.with(|stored| stored.set(HoverPath::BoardPortraitCreatureHover));
        FRAME.with(|stored| stored.set(0));
    }

    pub fn reset_board_portrait_opponent_creature_hover() {
        PATH.with(|stored| stored.set(HoverPath::BoardPortraitOpponentCreatureHover));
        FRAME.with(|stored| stored.set(0));
    }

    pub fn reset_board_landscape_creature_hover() {
        PATH.with(|stored| stored.set(HoverPath::BoardLandscapeCreatureHover));
        FRAME.with(|stored| stored.set(0));
    }

    #[must_use]
    pub fn path_at(frame: usize) -> Point<Pixels> {
        match PATH.with(Cell::get) {
            HoverPath::FanSweep => Self::fan_point(frame),
            HoverPath::FieldHover => Self::field_point(frame),
            HoverPath::BoardHandHover => Self::board_hand_point(),
            HoverPath::BoardPortraitHandHover => Self::board_portrait_hand_point(),
            HoverPath::BoardPortraitCreatureHover => Self::board_portrait_creature_point(),
            HoverPath::BoardPortraitOpponentCreatureHover => Self::board_opponent_creature_point(),
            HoverPath::BoardLandscapeCreatureHover => Self::board_landscape_creature_point(),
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
        let first_card = layout::BoardLayout::from_viewport(1280.0, 800.0).hand_card_rect(0, 7);
        first_card.x + 75.0
    }
}

impl PreviewPointer {
    pub(crate) fn fan_frame_point(first_centre: f32, progress: f32) -> Point<Pixels> {
        let stride = views::HandFan::stride(7, 1.0);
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

    pub(crate) fn board_hand_point() -> Point<Pixels> {
        let card = layout::BoardLayout::from_viewport(1280.0, 800.0).hand_card_rect(3, 7);
        Point {
            x: px(card.width.mul_add(0.5, card.x)),
            y: px(card.height.mul_add(0.4, card.y)),
        }
    }

    pub(crate) fn board_portrait_hand_point() -> Point<Pixels> {
        let card = layout::BoardLayout::from_viewport(800.0, 1280.0).hand_card_rect(3, 7);
        Point {
            x: px(card.width.mul_add(0.5, card.x)),
            y: px(card.height.mul_add(0.4, card.y)),
        }
    }

    pub(crate) fn board_portrait_creature_point() -> Point<Pixels> {
        let placed = layout::BoardLayout::from_viewport(800.0, 1280.0).point(
            486.0,
            640.0,
            layout::HorizontalAnchor::Centre,
            layout::VerticalAnchor::Bottom,
        );
        Point {
            x: px(placed.x),
            y: px(placed.y),
        }
    }

    pub(crate) fn busy_board(width: f32, height: f32) -> (View, layout::BoardLayout) {
        let mut engine = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let board = View::from_snapshot(&engine.snapshot(0), 0, 0, Vec::new());
        (board, layout::BoardLayout::from_viewport(width, height))
    }

    pub(crate) fn board_opponent_creature_point() -> Point<Pixels> {
        let (board, layout) = Self::busy_board(800.0, 1280.0);
        let centre = BoardView::hovered_centre(
            &board,
            &layout,
            board
                .players
                .get(1)
                .expect("two players")
                .battlefield
                .iter()
                .filter(|card| card.is_creature())
                .min_by(|left, right| {
                    BoardView::hovered_centre(&board, &layout, left)
                        .x
                        .partial_cmp(&BoardView::hovered_centre(&board, &layout, right).x)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .expect("opponent creature"),
        );
        Point {
            x: px(centre.x),
            y: px(centre.y),
        }
    }

    pub(crate) fn board_landscape_creature_point() -> Point<Pixels> {
        let (board, layout) = Self::busy_board(1280.0, 800.0);
        let centre = BoardView::hovered_centre(
            &board,
            &layout,
            board
                .players
                .first()
                .expect("two players")
                .battlefield
                .iter()
                .find(|card| card.name() == "Grizzly Bears")
                .expect("own creature"),
        );
        Point {
            x: px(centre.x),
            y: px(centre.y),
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
    use gpui::px;

    use crate::layout;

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
        PreviewPointer::reset_board_hand_hover();
        let hand = PreviewPointer::path_at(10);
        let card = layout::BoardLayout::from_viewport(1280.0, 800.0).hand_card_rect(3, 7);
        assert!(hand.x > px(card.x));
        assert!(hand.y > px(card.y));
        assert!(hand.y < px(800.0));
        PreviewPointer::reset_board_portrait_hand_hover();
        let hand = PreviewPointer::path_at(10);
        let card = layout::BoardLayout::from_viewport(800.0, 1280.0).hand_card_rect(3, 7);
        assert!(hand.x > px(card.x));
        assert!(hand.y > px(card.y));
        assert!(hand.y < px(1280.0));
        PreviewPointer::reset_board_portrait_creature_hover();
        let creature = PreviewPointer::path_at(10);
        assert_eq!(creature.x, px(486.0));
        assert_eq!(creature.y, px(640.0));
        PreviewPointer::reset_board_portrait_opponent_creature_hover();
        let opponent = PreviewPointer::path_at(10);
        assert!(f32::from(opponent.x) < 400.0, "{opponent:?}");
        assert!(
            f32::from(opponent.y) > 186.0 && f32::from(opponent.y) < 309.2,
            "{opponent:?}"
        );
        PreviewPointer::reset_board_landscape_creature_hover();
        let landscape = PreviewPointer::path_at(10);
        assert!(
            f32::from(landscape.x) > 0.0 && f32::from(landscape.x) < 1280.0,
            "{landscape:?}"
        );
        assert!(
            f32::from(landscape.y) > 0.0 && f32::from(landscape.y) < 800.0,
            "{landscape:?}"
        );
    }
}
