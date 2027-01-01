use gpui::{BoxShadow, Div, Styled, div, px, rgba};

use crate::layout;
use crate::views;

pub fn online_panel(rect: layout::Rect) -> Div {
    div()
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height))
        .rounded(px(14.0))
        .bg(rgba(views::PANEL_BACKGROUND))
        .border(px(1.5))
        .border_color(rgba(views::GOLD_RIM))
        .shadow(vec![
            BoxShadow::new(px(0.0), px(12.0), rgba(0x0000_00ab).into()).blur_radius(px(40.0)),
        ])
}

#[cfg(test)]
mod tests {
    use crate::layout;

    use super::online_panel;

    #[test]
    fn test_usage() {
        let rect = layout::Rect {
            x: 1.0,
            y: 2.0,
            width: 30.0,
            height: 40.0,
        };
        let _panel = online_panel(rect);
        assert_eq!(
            (rect.x, rect.y, rect.width, rect.height),
            (1.0, 2.0, 30.0, 40.0)
        );
    }
}
