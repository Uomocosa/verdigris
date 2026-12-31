use crate::BoardLayout;
use crate::layout;
use crate::views;

pub fn needed_list_width(layout: &BoardLayout, texts: &[String]) -> f32 {
    let scale = layout.scale;
    if layout.orientation == layout::Orientation::Portrait {
        return (layout.viewport_width - 32.0).max(0.0);
    }
    let longest = texts
        .iter()
        .map(|text| {
            (views::CHAR_WIDTH_EM
                * f32::from(u16::try_from(text.chars().count()).unwrap_or(u16::MAX)))
            .mul_add(views::LIST_TEXT_SIZE, views::LIST_SIDE_PADDING)
                * scale
        })
        .fold(0.0_f32, f32::max);
    longest
        .max(layout::LIST_WIDTH * scale)
        .min(layout::LIST_MAX_WIDTH * scale)
        .min((layout.viewport_width - 16.0).max(0.0))
}

// no test_usage necessary
