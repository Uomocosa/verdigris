use gpui::{FontWeight, IntoElement, ParentElement, Styled, TextAlign, div, px, rgb, rgba};

use crate::layout;
use crate::views;

pub fn plate_line(
    text: String,
    colour: u32,
    rect: layout::Rect,
    layout: &layout::BoardLayout,
) -> gpui::AnyElement {
    let scale = layout.scale;
    let align = if layout.orientation == layout::Orientation::Portrait {
        TextAlign::Center
    } else {
        TextAlign::Right
    };
    let bottom_gap = (rect.y + rect.height).mul_add(-1.0, layout.viewport_height);
    div()
        .absolute()
        .left(px(rect.x))
        .bottom(px(bottom_gap))
        .w(px(rect.width))
        .rounded(px(8.0 * scale))
        .bg(rgba(views::BADGE_BACKGROUND))
        .px(px(12.0 * scale))
        .py(px(2.0 * scale))
        .font_family("Inter")
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(13.0 * scale))
        .text_color(rgb(colour))
        .text_align(align)
        .child(text)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use crate::layout;

    use super::plate_line;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let plate = plate_line(
            "Choose a card".to_owned(),
            0x00ff_d98a,
            layout.prompt_rect(),
            &layout,
        );
        let _ = plate;
        assert_eq!(layout.prompt_rect().width, 194.0);
    }
}
