use crate::full;
use crate::text_box::{Rectangle, TextBox};
use crate::{CardFace, Pictures, TextLine};

pub fn text_box_svg(
    face: &CardFace,
    pictures: &Pictures,
    fill: &str,
    lines: &[TextLine],
) -> String {
    TextBox::svg(
        face,
        pictures,
        Rectangle {
            x: full::constants::TEXT_BOX_X,
            y: full::constants::TEXT_BOX_Y,
            width: full::constants::TEXT_BOX_WIDTH,
            height: full::constants::TEXT_BOX_HEIGHT,
        },
        fill,
        lines,
    )
}

// no test_usage necessary
