use crate::battlefield;
use crate::{CardFace, Change, Pictures};

pub fn power_toughness_svg(face: &CardFace, pictures: &Pictures) -> String {
    let Some(pt) = &face.power_toughness else {
        return String::new();
    };
    let width = battlefield::Tile::power_toughness_width(face, pictures);
    let height = battlefield::constants::PT_HEIGHT;
    let x = battlefield::constants::CARD_WIDTH - battlefield::constants::PT_RIGHT - width;
    let y = battlefield::constants::CARD_HEIGHT - battlefield::constants::PT_BOTTOM - height;
    let right = x + width;
    let bottom = y + height;
    let corner_scale = (width / (battlefield::constants::PT_RADIUS_X * 2.0))
        .min(height / (battlefield::constants::PT_RADIUS_Y * 2.0))
        .min(1.0);
    let rx = battlefield::constants::PT_RADIUS_X * corner_scale;
    let ry = battlefield::constants::PT_RADIUS_Y * corner_scale;
    let plate_path = format!(
        "M{} {}H{}A{rx} {ry} 0 0 1 {right} {}V{}A{rx} {ry} 0 0 1 {} {bottom}H{}A{rx} {ry} 0 0 1 {x} {}V{}A{rx} {ry} 0 0 1 {} {y}Z",
        x + rx,
        y,
        right - rx,
        y + ry,
        bottom - ry,
        right - rx,
        x + rx,
        bottom - ry,
        y + ry,
        x + rx,
    );
    let inner_corner_w = (rx - 1.0).max(0.0);
    let inner_corner_h = (ry - 1.0).max(0.0);
    let inner_path = format!(
        "M{} {}H{}A{inner_corner_w} {inner_corner_h} 0 0 1 {} {}V{}A{inner_corner_w} {inner_corner_h} 0 0 1 {} {}H{}A{inner_corner_w} {inner_corner_h} 0 0 1 {} {}V{}A{inner_corner_w} {inner_corner_h} 0 0 1 {} {}Z",
        x + 1.0 + inner_corner_w,
        y + 1.0,
        right - 1.0 - inner_corner_w,
        right - 1.0,
        y + 1.0 + inner_corner_h,
        bottom - 1.0 - inner_corner_h,
        right - 1.0 - inner_corner_w,
        bottom - 1.0,
        x + 1.0 + inner_corner_w,
        bottom - 1.0 - inner_corner_h,
        x + 1.0,
        y + 1.0 + inner_corner_h,
        x + 1.0 + inner_corner_w,
        y + 1.0,
    );
    let words = CardFace::escape_text(&pt.words);
    let strike = if pt.change == Change::Lost {
        "line-through"
    } else {
        "none"
    };
    format!(
        "<defs><filter id=\"pt-shadow\" x=\"-20%\" y=\"-40%\" width=\"140%\" height=\"180%\"><feGaussianBlur stdDeviation=\"0.75\"/></filter><linearGradient id=\"pt-bottom-shade\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#000000\" stop-opacity=\"0\"/><stop offset=\"1\" stop-color=\"#000000\" stop-opacity=\"0.27\"/></linearGradient><clipPath id=\"pt-clip\"><path d=\"{plate_path}\"/></clipPath></defs><path d=\"{plate_path}\" transform=\"translate(-1 1)\" fill=\"#000000\" opacity=\"0.87\" filter=\"url(#pt-shadow)\"/><path d=\"{plate_path}\" fill=\"url(#bar-grad)\"/><g clip-path=\"url(#pt-clip)\"><rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"1.5\" fill=\"#ffffff\" opacity=\"0.6\"/><rect x=\"{x}\" y=\"{}\" width=\"{width}\" height=\"3\" fill=\"url(#pt-bottom-shade)\"/></g><path d=\"{inner_path}\" fill=\"none\" stroke=\"#000000\" stroke-opacity=\"0.27\" stroke-width=\"1\"/><text x=\"{}\" y=\"{}\" font-family=\"Alegreya\" font-size=\"{}\" font-weight=\"800\" font-variation-settings=\"'wght' 800\" font-variant-numeric=\"lining-nums\" fill=\"{}\" text-anchor=\"middle\" dominant-baseline=\"central\" text-decoration=\"{strike}\">{words}</text>",
        bottom - 3.0,
        width.mul_add(0.5, x),
        height.mul_add(0.5, y),
        battlefield::constants::PT_TEXT_SIZE,
        CardFace::changed_color(pt.change),
    )
}

// no test_usage necessary
