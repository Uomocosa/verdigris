use std::fmt::Write as _;

use crate::battlefield;
use crate::{CardFace, Pictures};

pub fn name_bar_svg(face: &CardFace, pictures: &Pictures, line: &str) -> String {
    let band_x = battlefield::constants::BORDER_SIDE;
    let band_y = battlefield::constants::BORDER_TOP;
    let band_w =
        battlefield::constants::BORDER_SIDE.mul_add(-2.0, battlefield::constants::CARD_WIDTH);
    let title_x = band_x + battlefield::constants::NAME_BAR_INSET_X;
    let title_y = band_y + battlefield::constants::NAME_BAR_TOP;
    let title_w = battlefield::constants::NAME_BAR_INSET_X.mul_add(-2.0, band_w);
    let title_h = battlefield::constants::NAME_BAR_HEIGHT;
    let title_right = title_x + title_w;
    let title_bottom = title_y + title_h;
    let title_scale = (title_w / (battlefield::constants::NAME_BAR_RADIUS_X * 2.0))
        .min(title_h / (battlefield::constants::NAME_BAR_RADIUS_Y * 2.0))
        .min(1.0);
    let title_corner_w = battlefield::constants::NAME_BAR_RADIUS_X * title_scale;
    let title_corner_h = battlefield::constants::NAME_BAR_RADIUS_Y * title_scale;
    let title_path = format!(
        "M{} {title_y}H{}A{title_corner_w} {title_corner_h} 0 0 1 {title_right} {}V{}A{title_corner_w} {title_corner_h} 0 0 1 {} {title_bottom}H{}A{title_corner_w} {title_corner_h} 0 0 1 {title_x} {}V{}A{title_corner_w} {title_corner_h} 0 0 1 {} {title_y}Z",
        title_x + title_corner_w,
        title_right - title_corner_w,
        title_y + title_corner_h,
        title_bottom - title_corner_h,
        title_right - title_corner_w,
        title_x + title_corner_w,
        title_bottom - title_corner_h,
        title_y + title_corner_h,
        title_x + title_corner_w,
    );
    let border = battlefield::constants::NAME_BAR_BORDER;
    let border_corner_w = border.mul_add(-0.5, title_corner_w).max(0.0);
    let border_corner_h = border.mul_add(-0.5, title_corner_h).max(0.0);
    let border_inset = border * 0.5;
    let border_path = format!(
        "M{} {}H{}A{border_corner_w} {border_corner_h} 0 0 1 {} {}V{}A{border_corner_w} {border_corner_h} 0 0 1 {} {}H{}A{border_corner_w} {border_corner_h} 0 0 1 {} {}V{}A{border_corner_w} {border_corner_h} 0 0 1 {} {}Z",
        title_x + border_inset + border_corner_w,
        title_y + border_inset,
        title_right - border_inset - border_corner_w,
        title_right - border_inset,
        title_y + border_inset + border_corner_h,
        title_bottom - border_inset - border_corner_h,
        title_right - border_inset - border_corner_w,
        title_bottom - border_inset,
        title_x + border_inset + border_corner_w,
        title_bottom - border_inset - border_corner_h,
        title_x + border_inset,
        title_y + border_inset + border_corner_h,
        title_x + border_inset + border_corner_w,
        title_y + border_inset,
    );
    let text_x = title_x + border + battlefield::constants::NAME_BAR_PADDING_X;
    let text_centre_y = title_h.mul_add(0.5, title_y);
    let available = border.mul_add(
        -2.0,
        battlefield::constants::NAME_BAR_PADDING_X.mul_add(-2.0, title_w),
    );
    let (name_text, name_size) = battlefield::Tile::name_text(face, pictures, available);
    let name = CardFace::escape_text(&name_text);
    let mut out =
        format!("<defs><clipPath id=\"title-clip\"><path d=\"{title_path}\"/></clipPath></defs>");
    let _ = write!(
        out,
        "<path d=\"{title_path}\" transform=\"translate(0 1)\" fill=\"#000000\" opacity=\"0.47\" filter=\"url(#title-shadow)\"/><path d=\"{title_path}\" fill=\"url(#bar-grad)\"/><path d=\"{border_path}\" fill=\"none\" stroke=\"{line}\" stroke-width=\"{border}\"/><g clip-path=\"url(#title-clip)\"><rect x=\"{title_x}\" y=\"{}\" width=\"{title_w}\" height=\"1\" fill=\"#ffffff\" opacity=\"0.73\"/></g><text x=\"{text_x}\" y=\"{text_centre_y}\" font-family=\"Alegreya\" font-size=\"{name_size}\" font-weight=\"800\" font-variation-settings=\"'wght' 800\" fill=\"{}\" dominant-baseline=\"central\">{name}</text>",
        title_y + border,
        battlefield::constants::TITLE_INK,
    );
    out
}

// no test_usage necessary
