use crate::full::constants;
use crate::full::{FrameColors, FullCard};
use crate::text_box::{Rectangle, TextBox};
use crate::{CardFace, Change, Pictures};

pub fn svg(face: &CardFace, pictures: &Pictures) -> String {
    let colors = FrameColors::for_frame(face.frame);
    let name = CardFace::escape_text(&face.name);
    let type_words = CardFace::escape_text(&face.type_line.words);
    let type_fill = CardFace::changed_color(face.type_line.change);
    let type_strike = if face.type_line.change == Change::Lost {
        "line-through"
    } else {
        "none"
    };
    let text_box = TextBox::svg(
        face,
        pictures,
        Rectangle {
            x: constants::TEXT_BOX_X,
            y: constants::TEXT_BOX_Y,
            width: constants::TEXT_BOX_WIDTH,
            height: constants::TEXT_BOX_HEIGHT,
        },
        colors.text_box,
        &face.rules_text,
    );
    let field_path = format!(
        "M{} {}H{}V{}Q{} {} {} {}Z",
        constants::FIELD_X,
        constants::FIELD_Y,
        constants::FIELD_X + constants::FIELD_WIDTH,
        constants::FIELD_Y + constants::FIELD_HEIGHT,
        constants::FIELD_X + constants::FIELD_WIDTH,
        constants::FIELD_HEIGHT,
        constants::FIELD_X + constants::FIELD_WIDTH - 62.0,
        constants::FIELD_Y + constants::FIELD_HEIGHT
    );
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\"><defs><linearGradient id=\"bar-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><clipPath id=\"field-clip\"><path d=\"{field_path}\"/></clipPath><clipPath id=\"art-clip\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath><clipPath id=\"text-box-clip\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath>{}</defs><rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"36\" fill=\"{}\"/><path d=\"{field_path}\" fill=\"{}\"/><g clip-path=\"url(#field-clip)\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" filter=\"url(#card-noise)\" opacity=\"{}\"/></g><rect x=\"51\" y=\"106\" width=\"642\" height=\"862\" fill=\"{}\" opacity=\"0.9\"/>{}<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"15\" fill=\"url(#bar-grad)\" stroke=\"{}\" stroke-width=\"5\"/><g transform=\"translate(59 {}) scale(1 1.1) translate(0 -{})\"><text x=\"59\" y=\"{}\" font-family=\"Alegreya\" font-size=\"{}\" font-weight=\"700\" font-variation-settings=\"'wght' 700\" fill=\"#1a1616\" letter-spacing=\"0.5\">{name}</text></g>{}<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"15\" fill=\"url(#bar-grad)\" stroke=\"{}\" stroke-width=\"5\"/><g transform=\"translate(59 {}) scale(1 1.08) translate(0 -{})\"><text x=\"59\" y=\"{}\" font-family=\"Alegreya\" font-size=\"{}\" font-weight=\"700\" font-variation-settings=\"'wght' 700\" fill=\"{type_fill}\" text-decoration=\"{type_strike}\" letter-spacing=\"0.5\">{type_words}</text></g>{}{}{}{}</svg>",
        constants::CARD_WIDTH,
        constants::CARD_HEIGHT,
        constants::CARD_WIDTH,
        constants::CARD_HEIGHT,
        colors.bar_top,
        colors.bar_bottom,
        constants::ART_X,
        constants::ART_Y,
        constants::ART_WIDTH,
        constants::ART_HEIGHT,
        constants::TEXT_BOX_X,
        constants::TEXT_BOX_Y,
        constants::TEXT_BOX_WIDTH,
        constants::TEXT_BOX_HEIGHT,
        CardFace::noise_texture(
            constants::FIELD_WIDTH,
            constants::FIELD_HEIGHT,
            colors.noise_frequency_x,
            colors.noise_frequency_y,
            colors.noise_seed,
            colors.noise_opacity
        ),
        constants::CARD_WIDTH,
        constants::CARD_HEIGHT,
        constants::BORDER,
        colors.field,
        constants::FIELD_X,
        constants::FIELD_Y,
        constants::FIELD_WIDTH,
        constants::FIELD_HEIGHT,
        colors.noise_opacity,
        colors.line,
        FullCard::art_svg(face, pictures),
        constants::BAR_X,
        constants::TITLE_Y,
        constants::BAR_WIDTH,
        constants::TITLE_HEIGHT,
        colors.line,
        constants::TITLE_Y + 12.0,
        constants::TITLE_Y + 12.0,
        constants::TITLE_Y + 12.0 + constants::NAME_TEXT_SIZE,
        constants::NAME_TEXT_SIZE,
        FullCard::mana_svg(face, pictures),
        constants::BAR_X,
        constants::TYPE_Y,
        constants::BAR_WIDTH,
        constants::TYPE_HEIGHT,
        colors.line,
        constants::TYPE_Y + 10.0,
        constants::TYPE_Y + 10.0,
        constants::TYPE_Y + 10.0 + constants::TYPE_TEXT_SIZE,
        constants::TYPE_TEXT_SIZE,
        FullCard::set_symbol_svg(pictures),
        text_box,
        FullCard::plate_svg(face),
        FullCard::credits_svg(face)
    )
}
