use crate::full;
use crate::text_box::{Rectangle, TextBox};
use crate::{CardFace, Change, Pictures};

pub fn svg(face: &CardFace, pictures: &Pictures) -> String {
    let colors = full::FrameColors::for_frame(face.frame);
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
            x: full::constants::TEXT_BOX_X,
            y: full::constants::TEXT_BOX_Y,
            width: full::constants::TEXT_BOX_WIDTH,
            height: full::constants::TEXT_BOX_HEIGHT,
        },
        colors.text_box,
        &face.rules_text,
    );
    let field_path = format!(
        "M{} {}H{}V{}Q{} {} {} {}Z",
        full::constants::FIELD_X,
        full::constants::FIELD_Y,
        full::constants::FIELD_X + full::constants::FIELD_WIDTH,
        full::constants::FIELD_Y + full::constants::FIELD_HEIGHT,
        full::constants::FIELD_X + full::constants::FIELD_WIDTH,
        full::constants::FIELD_HEIGHT,
        full::constants::FIELD_X + full::constants::FIELD_WIDTH - 62.0,
        full::constants::FIELD_Y + full::constants::FIELD_HEIGHT
    );
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\"><defs><linearGradient id=\"bar-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient><clipPath id=\"field-clip\"><path d=\"{field_path}\"/></clipPath><clipPath id=\"art-clip\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath><clipPath id=\"text-box-clip\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath>{}</defs><rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"36\" fill=\"{}\"/><path d=\"{field_path}\" fill=\"{}\"/><g clip-path=\"url(#field-clip)\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"url(#card-noise)\" opacity=\"{}\"/></g><rect x=\"51\" y=\"106\" width=\"642\" height=\"862\" fill=\"{}\" opacity=\"0.9\"/>{}<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"15\" fill=\"url(#bar-grad)\" stroke=\"{}\" stroke-width=\"5\"/><g transform=\"translate(59 {}) scale(1 1.1) translate(0 -{})\"><text x=\"59\" y=\"{}\" font-family=\"Alegreya\" font-size=\"{}\" font-weight=\"700\" font-variation-settings=\"'wght' 700\" fill=\"#1a1616\" letter-spacing=\"0.5\">{name}</text></g>{}<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"15\" fill=\"url(#bar-grad)\" stroke=\"{}\" stroke-width=\"5\"/><g transform=\"translate(59 {}) scale(1 1.08) translate(0 -{})\"><text x=\"59\" y=\"{}\" font-family=\"Alegreya\" font-size=\"{}\" font-weight=\"700\" font-variation-settings=\"'wght' 700\" fill=\"{type_fill}\" text-decoration=\"{type_strike}\" letter-spacing=\"0.5\">{type_words}</text></g>{}{}{}{}</svg>",
        full::constants::CARD_WIDTH,
        full::constants::CARD_HEIGHT,
        full::constants::CARD_WIDTH,
        full::constants::CARD_HEIGHT,
        colors.bar_top,
        colors.bar_bottom,
        full::constants::ART_X,
        full::constants::ART_Y,
        full::constants::ART_WIDTH,
        full::constants::ART_HEIGHT,
        full::constants::TEXT_BOX_X,
        full::constants::TEXT_BOX_Y,
        full::constants::TEXT_BOX_WIDTH,
        full::constants::TEXT_BOX_HEIGHT,
        CardFace::noise_texture(
            full::constants::FIELD_WIDTH,
            full::constants::FIELD_HEIGHT,
            colors.noise_frequency_x,
            colors.noise_frequency_y,
            colors.noise_seed,
            colors.noise_opacity
        ),
        full::constants::CARD_WIDTH,
        full::constants::CARD_HEIGHT,
        full::constants::BORDER,
        colors.field,
        full::constants::FIELD_X,
        full::constants::FIELD_Y,
        full::constants::FIELD_WIDTH,
        full::constants::FIELD_HEIGHT,
        colors.noise_opacity,
        colors.line,
        full::Page::art_svg(face, pictures),
        full::constants::BAR_X,
        full::constants::TITLE_Y,
        full::constants::BAR_WIDTH,
        full::constants::TITLE_HEIGHT,
        colors.line,
        full::constants::TITLE_Y + 12.0,
        full::constants::TITLE_Y + 12.0,
        full::constants::TITLE_Y + 12.0 + full::constants::NAME_TEXT_SIZE,
        full::constants::NAME_TEXT_SIZE,
        full::Page::mana_svg(face, pictures),
        full::constants::BAR_X,
        full::constants::TYPE_Y,
        full::constants::BAR_WIDTH,
        full::constants::TYPE_HEIGHT,
        colors.line,
        full::constants::TYPE_Y + 10.0,
        full::constants::TYPE_Y + 10.0,
        full::constants::TYPE_Y + 10.0 + full::constants::TYPE_TEXT_SIZE,
        full::constants::TYPE_TEXT_SIZE,
        full::Page::set_symbol_svg(pictures),
        text_box,
        full::Page::plate_svg(face),
        full::Page::credits_svg(face)
    )
}

// no test_usage necessary
