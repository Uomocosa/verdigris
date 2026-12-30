use crate::battlefield;
use crate::{CardFace, Pictures};

pub fn svg(face: &CardFace, pictures: &Pictures) -> String {
    let colors = battlefield::FrameColors::for_frame(face.frame);
    let band_x = battlefield::constants::BORDER_SIDE;
    let band_y = battlefield::constants::BORDER_TOP;
    let band_w = battlefield::constants::CARD_WIDTH
        - battlefield::constants::BORDER_SIDE
        - battlefield::constants::BORDER_SIDE;
    let band_h = battlefield::constants::CARD_HEIGHT
        - battlefield::constants::BORDER_TOP
        - battlefield::constants::BORDER_BOTTOM;
    let name_size = if face.name.chars().count() > battlefield::constants::NAME_LONG_OVER {
        battlefield::constants::NAME_TEXT_SIZE_LONG
    } else {
        battlefield::constants::NAME_TEXT_SIZE
    };
    let art_x = band_x + 5.0;
    let art_y = band_y + 19.0;
    let art_w = band_w - 10.0;
    let art_h = band_y + band_h - 4.0 - art_y;
    let name = CardFace::escape_text(&face.name);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\"><defs><linearGradient id=\"frame-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><linearGradient id=\"bar-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><linearGradient id=\"counter-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><clipPath id=\"card-clip\"><rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"7\"/></clipPath><clipPath id=\"band-clip\"><rect x=\"{band_x}\" y=\"{band_y}\" width=\"{band_w}\" height=\"{band_h}\" rx=\"6\"/></clipPath><clipPath id=\"art-clip\"><rect x=\"{art_x}\" y=\"{art_y}\" width=\"{art_w}\" height=\"{art_h}\" rx=\"1.5\"/></clipPath>{}</defs><rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"7\" fill=\"{}\"/><rect x=\"{band_x}\" y=\"{band_y}\" width=\"{band_w}\" height=\"{band_h}\" rx=\"6\" fill=\"url(#frame-grad)\"/><g clip-path=\"url(#band-clip)\"><rect x=\"{band_x}\" y=\"{band_y}\" width=\"{band_w}\" height=\"{band_h}\" fill=\"url(#card-noise)\" opacity=\"{}\"/></g><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"url(#bar-grad)\" stroke=\"{}\" stroke-width=\"1.2\"/><text x=\"{}\" y=\"{}\" font-family=\"Alegreya\" font-size=\"{name_size}\" font-weight=\"800\" font-variation-settings=\"'wght' 800\" fill=\"{}\" dominant-baseline=\"central\">{name}</text>{}{}{}{}{}</svg>",
        battlefield::constants::CARD_WIDTH,
        battlefield::constants::CARD_HEIGHT,
        battlefield::constants::CARD_WIDTH,
        battlefield::constants::CARD_HEIGHT,
        colors.frame_top,
        colors.frame_bottom,
        colors.bar_top,
        colors.bar_bottom,
        battlefield::constants::COUNTER_TOP,
        battlefield::constants::COUNTER_BOTTOM,
        battlefield::constants::CARD_WIDTH,
        battlefield::constants::CARD_HEIGHT,
        CardFace::noise_texture(
            band_w,
            band_h,
            colors.noise_frequency_x,
            colors.noise_frequency_y,
            colors.noise_seed,
            colors.noise_opacity
        ),
        battlefield::constants::CARD_WIDTH,
        battlefield::constants::CARD_HEIGHT,
        crate::constants::OUTER_BORDER,
        colors.noise_opacity,
        band_x + 1.5,
        band_y + 1.5,
        band_w - 3.0,
        battlefield::constants::NAME_BAR_HEIGHT,
        colors.line,
        band_x + 6.5,
        battlefield::constants::NAME_BAR_HEIGHT.mul_add(0.5, band_y + 1.5),
        crate::constants::INK,
        battlefield::Tile::art_svg(face, pictures),
        battlefield::Tile::badges_svg(face),
        battlefield::Tile::counters_svg(face),
        battlefield::Tile::power_toughness_svg(face),
        battlefield::Tile::tapped_svg(face)
    )
}

// no test_usage necessary
