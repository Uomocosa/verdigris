use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb};

use crate::BoardView;
use crate::constants::{BRASS, BRASS_LINE_OPACITY, TABLE_EDGE};
use crate::layout;

const BAND: f32 = 11.0;
const BRASS_INSET: f32 = 11.5;
const BRASS_WIDTH: f32 = 1.5;
const BRASS_RADIUS: f32 = 5.0;

pub fn edge(layout: &layout::BoardLayout) -> AnyElement {
    let scale = layout.table_scale;
    let band = BAND * scale;
    let brass_inset = BRASS_INSET * scale;
    let brass_width = BRASS_WIDTH * scale;
    div()
        .absolute()
        .inset_0()
        .child(div().absolute().top(px(0.0)).left(px(0.0)).w_full().h(px(band)).bg(rgb(TABLE_EDGE)))
        .child(
            div().absolute().bottom(px(0.0)).left(px(0.0)).w_full().h(px(band)).bg(rgb(TABLE_EDGE)),
        )
        .child(div().absolute().left(px(0.0)).top(px(0.0)).w(px(band)).h_full().bg(rgb(TABLE_EDGE)))
        .child(
            div().absolute().right(px(0.0)).top(px(0.0)).w(px(band)).h_full().bg(rgb(TABLE_EDGE)),
        )
        .child(
            div()
                .absolute()
                .left(px(brass_inset))
                .top(px(brass_inset))
                .right(px(brass_inset))
                .bottom(px(brass_inset))
                .border_l(px(brass_width))
                .border_r(px(brass_width))
                .border_t(px(brass_width))
                .border_b(px(brass_width))
                .border_color(rgb(BRASS).opacity(BRASS_LINE_OPACITY))
                .rounded(px(BRASS_RADIUS * scale)),
        )
        .child(BoardView::corners(layout))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::layout;

    use super::edge;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        edge(&layout);
        assert!(layout.viewport_width > layout.viewport_height);
    }
}
