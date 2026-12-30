use crate::CardFace;
use crate::Pictures;

pub fn symbol_markup(pictures: &Pictures, name: &str, x: f32, y: f32, size: f32) -> String {
    let Some(svg) = pictures.symbol_svg(name) else {
        let letter = CardFace::escape_text(name.trim_matches(|c| c == '{' || c == '}'));
        let centre = size * 0.5;
        let font_size = size * 0.5;
        return format!(
            "<g><circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"#cbccc2\" stroke=\"#111111\" \
             stroke-width=\"2\"/><text x=\"{}\" y=\"{}\" font-family=\"Inter\" font-size=\"{font_size}\" \
             font-weight=\"700\" text-anchor=\"middle\" dominant-baseline=\"central\" \
             fill=\"#111111\">{letter}</text></g>",
            x + centre,
            y + centre,
            centre,
            x + centre,
            y + centre
        );
    };
    let Some(open_end) = svg.find('>') else {
        return String::new();
    };
    let Some(close_start) = svg.rfind("</svg") else {
        return String::new();
    };
    if close_start <= open_end {
        return String::new();
    }
    let header = svg.get(..=open_end).unwrap_or("");
    let inner = svg.get(open_end.saturating_add(1)..close_start).unwrap_or("");
    let (view_x, view_y, view_w, view_h) =
        Pictures::parse_view_box(header).unwrap_or((0.0, 0.0, 100.0, 100.0));
    if view_w <= 0.0 || view_h <= 0.0 {
        return String::new();
    }
    let scale_x = size / view_w;
    let scale_y = size / view_h;
    format!(
        "<g transform=\"translate({x} {y}) scale({scale_x} {scale_y}) \
         translate({} {})\">{inner}</g>",
        -view_x, -view_y
    )
}

// no test_usage necessary
