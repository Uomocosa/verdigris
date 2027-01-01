use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, rgba};

use crate::BoardView;
use crate::Session;
use crate::layout;
use crate::online;

pub fn online_overlay(width: f32, height: f32) -> Option<AnyElement> {
    let snapshot = BoardView::online_snapshot();
    if snapshot.screen == online::Screen::Board && !snapshot.lost {
        return None;
    }
    let mut root = div().absolute().inset_0();
    let mut elements: Vec<online::PageElement> = Vec::new();
    match snapshot.screen {
        online::Screen::Start => {
            let (panel, found) = BoardView::online_start_panel(&snapshot, width, height);
            elements = found;
            root = root.child(div().absolute().inset_0().bg(rgba(0x0000_004d))).child(panel);
        }
        online::Screen::Waiting => {
            let (panel, found) = BoardView::online_waiting_panel(&snapshot, width, height);
            elements = found;
            root = root.child(div().absolute().inset_0().bg(rgba(0x0000_004d))).child(panel);
        }
        online::Screen::Closed => {
            let (panel, found) = BoardView::online_closed_panel(&snapshot, width, height);
            elements = found;
            root = root.child(div().absolute().inset_0().bg(rgba(0x0000_004d))).child(panel);
        }
        online::Screen::Board => {}
    }
    if snapshot.lost {
        let pill_w = 320.0_f32.min((width - 16.0).max(120.0));
        let board = layout::BoardLayout::from_viewport(width, height);
        let (centre_x, centre_y) = match board.orientation {
            layout::Orientation::Landscape => {
                (layout::QUESTION_CENTRE_X, layout::QUESTION_CENTRE_Y)
            }
            layout::Orientation::Portrait => (
                layout::PORTRAIT_QUESTION_CENTRE_X,
                layout::PORTRAIT_QUESTION_CENTRE_Y,
            ),
        };
        let centre = board.point(
            centre_x,
            centre_y,
            layout::HorizontalAnchor::Centre,
            layout::VerticalAnchor::Centre,
        );
        root = root.child(div().absolute().inset_0().bg(rgba(0x0000_0080))).child(
            BoardView::online_pill(
                "Connection lost. Trying again\u{2026}",
                pill_w,
                (width - pill_w) / 2.0,
                centre.y - 22.0,
            ),
        );
    }
    if snapshot.screen != online::Screen::Board
        && let Some(toast) = &snapshot.toast
        && !toast.is_empty()
    {
        let text_w: f32 = toast.chars().fold(48.0, |total, _| total + 8.0);
        let pill_w = (text_w.min(width - 24.0)).max(120.0);
        root = root.child(BoardView::online_pill(
            toast,
            pill_w,
            (width - pill_w) / 2.0,
            18.0,
        ));
    }
    if snapshot.screen != online::Screen::Board {
        Session::with_global(|session| session.publish_screen_elements(elements));
    }
    Some(root.into_any_element())
}

// no test_usage necessary
