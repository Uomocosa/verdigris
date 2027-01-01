use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px};

pub fn online_centred(
    text: &str,
    height: f32,
    size: f32,
    colour: gpui::Hsla,
    alegreya: bool,
) -> AnyElement {
    let mut div = div()
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .text_center()
        .font_family(if alegreya { "Alegreya" } else { "Inter" })
        .text_size(px(size))
        .text_color(colour);
    if alegreya {
        div = div.font_weight(FontWeight::EXTRA_BOLD);
    }
    div.child(text.to_owned()).into_any_element()
}

// no test_usage necessary
