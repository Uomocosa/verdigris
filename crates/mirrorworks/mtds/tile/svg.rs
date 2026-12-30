use std::fmt::Write as _;

use crate::battlefield;
use crate::{CardFace, Pictures};

pub fn svg(face: &CardFace, pictures: &Pictures, device_size: Option<(u32, u32)>) -> String {
    let colors = battlefield::FrameColors::for_frame(face.frame);
    let card_w = battlefield::constants::CARD_WIDTH;
    let card_h = battlefield::constants::CARD_HEIGHT;
    let band_x = battlefield::constants::BORDER_SIDE;
    let band_y = battlefield::constants::BORDER_TOP;
    let band_w = battlefield::constants::BORDER_SIDE.mul_add(-2.0, card_w);
    let band_h =
        card_h - battlefield::constants::BORDER_TOP - battlefield::constants::BORDER_BOTTOM;
    let band_bottom = band_y + band_h;
    let band_path = battlefield::Tile::band_path();
    let noise = CardFace::noise_texture(
        band_w,
        band_h,
        colors.noise_frequency_x,
        colors.noise_frequency_y,
        colors.noise_seed,
        colors.noise_opacity,
    );
    let tapped_filter = if face.is_tapped {
        format!(
            "<filter id=\"tapped-filter\" x=\"0\" y=\"0\" width=\"100%\" height=\"100%\" color-interpolation-filters=\"sRGB\"><feColorMatrix values=\"{}\"/></filter>",
            battlefield::constants::TAPPED_COLOR_MATRIX
        )
    } else {
        String::new()
    };
    let art_x = band_x + battlefield::constants::ART_PADDING_X;
    let art_y = band_y + battlefield::constants::ART_PADDING_TOP;
    let art_w = battlefield::constants::ART_PADDING_X.mul_add(-2.0, band_w);
    let art_h = band_bottom - battlefield::constants::ART_PADDING_BOTTOM - art_y;
    let mut head = String::new();
    let _ = write!(
        head,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{card_w}\" height=\"{card_h}\" viewBox=\"0 0 {card_w} {card_h}\"><defs><linearGradient id=\"frame-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><linearGradient id=\"bar-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><linearGradient id=\"counter-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><filter id=\"title-shadow\" x=\"-5%\" y=\"-30%\" width=\"110%\" height=\"180%\"><feGaussianBlur stdDeviation=\"0.5\"/></filter>{tapped_filter}<clipPath id=\"card-clip\"><rect x=\"0\" y=\"0\" width=\"{card_w}\" height=\"{card_h}\" rx=\"7\"/></clipPath><clipPath id=\"band-clip\"><path d=\"{band_path}\"/></clipPath><clipPath id=\"art-clip\"><rect x=\"{art_x}\" y=\"{art_y}\" width=\"{art_w}\" height=\"{art_h}\" rx=\"{}\"/></clipPath>{noise}</defs>",
        colors.frame_top,
        colors.frame_bottom,
        colors.bar_top,
        colors.bar_bottom,
        battlefield::constants::COUNTER_COLOR_TOP,
        battlefield::constants::COUNTER_BOTTOM,
        battlefield::constants::ART_RADIUS,
    );
    let mut inner = String::new();
    let _ = write!(
        inner,
        "<rect x=\"0\" y=\"0\" width=\"{card_w}\" height=\"{card_h}\" rx=\"7\" fill=\"{}\"/><g clip-path=\"url(#card-clip)\"><rect x=\"0\" y=\"0\" width=\"{card_w}\" height=\"1\" fill=\"#ffffff\" opacity=\"0.18\"/></g><path d=\"{band_path}\" fill=\"url(#frame-grad)\"/><g clip-path=\"url(#band-clip)\"><rect x=\"{band_x}\" y=\"{band_y}\" width=\"{band_w}\" height=\"{band_h}\" fill=\"url(#card-noise)\" opacity=\"{}\"/><rect x=\"{band_x}\" y=\"{band_y}\" width=\"{band_w}\" height=\"1\" fill=\"#ffffff\" opacity=\"0.33\"/><rect x=\"{band_x}\" y=\"{}\" width=\"{band_w}\" height=\"1\" fill=\"#000000\" opacity=\"0.4\"/></g>",
        crate::constants::OUTER_BORDER,
        colors.noise_opacity,
        band_bottom - 1.0,
    );
    inner.push_str(&battlefield::Tile::art_svg(face, pictures, device_size));
    inner.push_str(&battlefield::Tile::name_bar_svg(
        face,
        pictures,
        colors.line,
    ));
    inner.push_str(&battlefield::Tile::badges_svg(face, pictures));
    inner.push_str(&battlefield::Tile::counters_svg(face));
    inner.push_str(&battlefield::Tile::power_toughness_svg(face, pictures));
    if face.is_tapped {
        format!(
            "{head}<g filter=\"url(#tapped-filter)\">{inner}</g>{}</svg>",
            battlefield::Tile::tapped_svg(face)
        )
    } else {
        format!("{head}{inner}{}</svg>", battlefield::Tile::tapped_svg(face))
    }
}

// no test_usage necessary
