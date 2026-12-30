use crate::text_box::constants;
use crate::text_box::{Rectangle, TextBox};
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
    let options = CardFace::svg_options(pictures);
    let inner_width = rectangle.width - constants::PADDING_X - constants::PADDING_X;
    let available_height = rectangle.height - constants::PADDING_TOP - constants::PADDING_BOTTOM;
    let mut size = constants::TEXT_SIZE;
    let mut fragments: Vec<String> = Vec::new();
    let mut total_height = 0.0_f32;
    for _attempt in 0..4 {
        fragments.clear();
        let mut y = 0.0_f32;
        for paragraph in lines {
            let (mut parts, used) = TextBox::paragraph_svg(
                pictures,
                &options,
                rectangle,
                paragraph,
                false,
                size,
                inner_width,
                y,
            );
            fragments.append(&mut parts);
            y += used;
            y = size.mul_add(0.35, y);
        }
        if let Some(flavor) = &face.flavor_text
            && !flavor.is_empty()
        {
            y += constants::FLAVOR_LINE_GAP;
            let line_y = rectangle.y + y;
            fragments.push(format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{inner_width}\" height=\"2\" fill=\"#000000\" fill-opacity=\"0.25\"/><rect x=\"{}\" y=\"{}\" width=\"{inner_width}\" height=\"2\" fill=\"#ffffff\" fill-opacity=\"0.6\"/>",
                rectangle.x + constants::PADDING_X,
                line_y + 2.0,
                rectangle.x + constants::PADDING_X,
                line_y
            ));
            y += 2.0 + constants::FLAVOR_LINE_GAP;
            let flavor_line = TextLine {
                words: flavor.clone(),
                change: Change::Printed,
            };
            let (mut parts, used) = TextBox::paragraph_svg(
                pictures,
                &options,
                rectangle,
                &flavor_line,
                true,
                size,
                inner_width,
                y,
            );
            fragments.append(&mut parts);
            y += used;
        }
        total_height = y;
        if total_height <= available_height || total_height <= 0.0 {
            break;
        }
        let scale = available_height / total_height;
        if scale >= 0.98 || size < 6.0 {
            break;
        }
        size *= scale.max(0.4);
    }
    let shift = if total_height < rectangle.height {
        (rectangle.height - total_height) * 0.5
    } else {
        constants::PADDING_TOP
    };
    format!(
        "<g><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"6\" fill=\"{fill}\"/><g clip-path=\"url(#text-box-clip)\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" filter=\"url(#card-noise)\" opacity=\"0.28\"/></g><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"6\" fill=\"none\" stroke=\"#000000\" stroke-opacity=\"0.2\"/><g transform=\"translate(0 {shift})\">{}</g></g>",
        rectangle.x,
        rectangle.y,
        rectangle.width,
        rectangle.height,
        rectangle.x,
        rectangle.y,
        rectangle.width,
        rectangle.height,
        rectangle.x,
        rectangle.y,
        rectangle.width,
        rectangle.height,
        fragments.concat()
    )
}
