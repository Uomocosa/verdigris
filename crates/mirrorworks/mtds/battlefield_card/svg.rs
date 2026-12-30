use crate::battlefield::constants;
use crate::battlefield::{BattlefieldCard, FrameColors};
use crate::{CardFace, Pictures};

pub fn svg(face: &CardFace, pictures: &Pictures) -> String {
    let colors = FrameColors::for_frame(face.frame);
    let band_x = constants::BORDER_SIDE;
    let band_y = constants::BORDER_TOP;
    let band_w = constants::CARD_WIDTH - constants::BORDER_SIDE - constants::BORDER_SIDE;
    let band_h = constants::CARD_HEIGHT - constants::BORDER_TOP - constants::BORDER_BOTTOM;
    let name_size = if face.name.chars().count() > constants::NAME_LONG_OVER {
        constants::NAME_TEXT_SIZE_LONG
    } else {
        constants::NAME_TEXT_SIZE
    };
    let art_x = band_x + 5.0;
    let art_y = band_y + 19.0;
    let art_w = band_w - 10.0;
    let art_h = band_y + band_h - 4.0 - art_y;
    let name = CardFace::escape_text(&face.name);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\"><defs><linearGradient id=\"frame-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><linearGradient id=\"bar-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><linearGradient id=\"counter-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><clipPath id=\"card-clip\"><rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"7\"/></clipPath><clipPath id=\"band-clip\"><rect x=\"{band_x}\" y=\"{band_y}\" width=\"{band_w}\" height=\"{band_h}\" rx=\"6\"/></clipPath><clipPath id=\"art-clip\"><rect x=\"{art_x}\" y=\"{art_y}\" width=\"{art_w}\" height=\"{art_h}\" rx=\"1.5\"/></clipPath>{}</defs><rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"7\" fill=\"{}\"/><rect x=\"{band_x}\" y=\"{band_y}\" width=\"{band_w}\" height=\"{band_h}\" rx=\"6\" fill=\"url(#frame-grad)\"/><g clip-path=\"url(#band-clip)\"><rect x=\"{band_x}\" y=\"{band_y}\" width=\"{band_w}\" height=\"{band_h}\" filter=\"url(#card-noise)\" opacity=\"{}\"/></g><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"url(#bar-grad)\" stroke=\"{}\" stroke-width=\"1.2\"/><text x=\"{}\" y=\"{}\" font-family=\"Alegreya\" font-size=\"{name_size}\" font-weight=\"800\" font-variation-settings=\"'wght' 800\" fill=\"{}\" dominant-baseline=\"central\">{name}</text>{}{}{}{}{}</svg>",
        constants::CARD_WIDTH,
        constants::CARD_HEIGHT,
        constants::CARD_WIDTH,
        constants::CARD_HEIGHT,
        colors.frame_top,
        colors.frame_bottom,
        colors.bar_top,
        colors.bar_bottom,
        constants::COUNTER_TOP,
        constants::COUNTER_BOTTOM,
        constants::CARD_WIDTH,
        constants::CARD_HEIGHT,
        CardFace::noise_texture(
            band_w,
            band_h,
            colors.noise_frequency_x,
            colors.noise_frequency_y,
            colors.noise_seed,
            colors.noise_opacity
        ),
        constants::CARD_WIDTH,
        constants::CARD_HEIGHT,
        crate::constants::OUTER_BORDER,
        colors.noise_opacity,
        band_x + 1.5,
        band_y + 1.5,
        band_w - 3.0,
        constants::NAME_BAR_HEIGHT,
        colors.line,
        band_x + 6.5,
        constants::NAME_BAR_HEIGHT.mul_add(0.5, band_y + 1.5),
        crate::constants::INK,
        BattlefieldCard::art_svg(face, pictures),
        BattlefieldCard::badges_svg(face),
        BattlefieldCard::counters_svg(face),
        BattlefieldCard::power_toughness_svg(face),
        BattlefieldCard::tapped_svg(face)
    )
}
