use crate::text_box;
use crate::text_box::{Layout, ParagraphPieces, Rectangle, TextBox};
use crate::{CardFace, Change, Pictures, TextLine};

pub fn svg(
    face: &CardFace,
    pictures: &Pictures,
    rectangle: Rectangle,
    fill: &str,
    lines: &[TextLine],
) -> String {
    if rectangle.width <= 0.0 || rectangle.height <= 0.0 {
        return String::new();
    }
    let options = CardFace::svg_options(pictures, None);
    let paragraphs: Vec<ParagraphPieces> = lines
        .iter()
        .map(|line| TextBox::pieces_of_text(&line.words, false, line.change, pictures, &options))
        .collect();
    let flavor = face
        .flavor_text
        .as_deref()
        .filter(|text| !text.trim().is_empty())
        .map(|text| TextBox::pieces_of_text(text, true, Change::Printed, pictures, &options));
    let flavor_lines = flavor.as_ref().map(|pieces| &pieces.hard_lines);
    let available =
        rectangle.height - text_box::constants::PADDING_TOP - text_box::constants::PADDING_BOTTOM;
    let mut chosen: Option<(f32, Layout)> = None;
    for with_flavor in [true, false] {
        let active_flavor = if with_flavor { flavor_lines } else { None };
        if with_flavor && active_flavor.is_none() {
            continue;
        }
        let mut size = text_box::constants::TEXT_SIZE;
        loop {
            let layout = TextBox::laid_out(&paragraphs, active_flavor, size, rectangle);
            if layout.height <= available && !layout.under_panel {
                chosen = Some((size, layout));
                break;
            }
            if size <= text_box::constants::MIN_TEXT_SIZE {
                break;
            }
            size = (size - text_box::constants::TEXT_STEP).max(text_box::constants::MIN_TEXT_SIZE);
        }
        if chosen.is_some() {
            break;
        }
    }
    let (size, layout) = chosen.unwrap_or_else(|| {
        (
            text_box::constants::MIN_TEXT_SIZE,
            TextBox::laid_out(
                &paragraphs,
                None,
                text_box::constants::MIN_TEXT_SIZE,
                rectangle,
            ),
        )
    });
    format!(
        "<g>{}<g>{}</g></g>",
        TextBox::background_svg(rectangle, fill),
        TextBox::rows_svg(pictures, rectangle, &layout, size)
    )
}

// no test_usage necessary
