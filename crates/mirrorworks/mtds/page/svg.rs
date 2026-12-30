use crate::full;
use crate::{CardFace, Change, Pictures};

pub fn svg(face: &CardFace, pictures: &Pictures, device_size: Option<(u32, u32)>) -> String {
    let colors = full::FrameColors::for_frame(face.frame);
    let text_box = full::Page::text_box_svg(face, pictures, colors.text_box, &face.rules_text);
    let field_path = full::Page::field_path();
    let mana_count = f32::from(u16::try_from(face.mana_cost.len()).unwrap_or(u16::MAX));
    let mana_width =
        (full::constants::MANA_SYMBOL_SIZE + full::constants::MANA_SYMBOL_GAP) * mana_count;
    let name_available = (if face.mana_cost.is_empty() {
        full::constants::BAR_CONTENT_RIGHT
    } else {
        full::constants::BAR_CONTENT_RIGHT - mana_width - full::constants::BAR_TEXT_GAP
    }) - full::constants::BAR_TEXT_X;
    let (set_symbol, set_width) = full::Page::set_symbol_svg(pictures);
    let type_available = (if set_width > 0.0 {
        full::constants::BAR_CONTENT_RIGHT - set_width - full::constants::BAR_TEXT_GAP
    } else {
        full::constants::BAR_CONTENT_RIGHT
    }) - full::constants::BAR_TEXT_X;
    let type_strike = if face.type_line.change == Change::Lost {
        "line-through"
    } else {
        "none"
    };
    let name_text = full::Page::bar_text_svg(
        &face.name,
        full::constants::NAME_TEXT_SIZE,
        full::constants::NAME_STRETCH,
        full::constants::NAME_WORD_SPACING,
        name_available,
        full::constants::TITLE_HEIGHT.mul_add(0.5, full::constants::TITLE_Y),
        "#1a1616",
        "none",
        pictures,
    );
    let type_text = full::Page::bar_text_svg(
        &face.type_line.words,
        full::constants::TYPE_TEXT_SIZE,
        full::constants::TYPE_STRETCH,
        full::constants::TYPE_WORD_SPACING,
        type_available,
        full::constants::TYPE_HEIGHT.mul_add(0.5, full::constants::TYPE_Y),
        CardFace::changed_color(face.type_line.change),
        type_strike,
        pictures,
    );
    let noise = CardFace::noise_texture(
        full::constants::FIELD_WIDTH,
        full::constants::FIELD_HEIGHT,
        colors.noise_frequency_x,
        colors.noise_frequency_y,
        colors.noise_seed,
        colors.noise_opacity,
    );
    let card_w = full::constants::CARD_WIDTH;
    let card_h = full::constants::CARD_HEIGHT;
    let tb_x = full::constants::TEXT_BOX_X;
    let tb_y = full::constants::TEXT_BOX_Y;
    let tb_w = full::constants::TEXT_BOX_WIDTH;
    let tb_h = full::constants::TEXT_BOX_HEIGHT;
    let backing_x = full::constants::BACKING_X;
    let backing_y = full::constants::BACKING_Y;
    let backing_w = full::constants::BACKING_WIDTH;
    let backing_h = full::constants::BACKING_HEIGHT;
    let art_inner_x = full::constants::ART_X + full::constants::ART_BORDER_WIDTH;
    let art_inner_y = full::constants::ART_Y + full::constants::ART_BORDER_WIDTH;
    let art_inner_w = full::constants::ART_BORDER_WIDTH.mul_add(-2.0, full::constants::ART_WIDTH);
    let art_inner_h = full::constants::ART_BORDER_WIDTH.mul_add(-2.0, full::constants::ART_HEIGHT);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{card_w}\" height=\"{card_h}\" viewBox=\"0 0 {card_w} {card_h}\"><defs><linearGradient id=\"bar-grad\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{bar_top}\"/><stop offset=\"1\" stop-color=\"{bar_bottom}\"/></linearGradient><clipPath id=\"field-clip\"><path d=\"{field_path}\"/></clipPath><clipPath id=\"art-clip\"><rect x=\"{art_inner_x}\" y=\"{art_inner_y}\" width=\"{art_inner_w}\" height=\"{art_inner_h}\"/></clipPath><clipPath id=\"text-box-clip\"><rect x=\"{tb_x}\" y=\"{tb_y}\" width=\"{tb_w}\" height=\"{tb_h}\"/></clipPath>{noise}</defs><rect x=\"0\" y=\"0\" width=\"{card_w}\" height=\"{card_h}\" rx=\"36\" fill=\"{border}\"/><path d=\"{field_path}\" fill=\"{field}\"/><g clip-path=\"url(#field-clip)\"><rect x=\"{field_x}\" y=\"{field_y}\" width=\"{field_w}\" height=\"{field_h}\" fill=\"url(#card-noise)\" opacity=\"{noise_opacity}\"/><path d=\"{field_path}\" fill=\"none\" stroke=\"#000000\" stroke-opacity=\"0.53\" stroke-width=\"6\"/></g><rect x=\"{backing_x}\" y=\"{backing_y}\" width=\"{backing_w}\" height=\"{backing_h}\" fill=\"#000000\" opacity=\"0.15\" transform=\"translate(-5 5)\"/><rect x=\"{backing_x}\" y=\"{backing_y}\" width=\"{backing_w}\" height=\"{backing_h}\" fill=\"#000000\" opacity=\"0.35\" transform=\"translate(-3 3)\"/><rect x=\"{backing_x}\" y=\"{backing_y}\" width=\"{backing_w}\" height=\"{backing_h}\" fill=\"{line}\"/>{art}{title_bar}{name_text}{mana}{type_bar}{type_text}{set_symbol}{text_box}{plate}{credits}</svg>",
        bar_top = colors.bar_top,
        bar_bottom = colors.bar_bottom,
        border = full::constants::BORDER,
        field = colors.field,
        field_x = full::constants::FIELD_X,
        field_y = full::constants::FIELD_Y,
        field_w = full::constants::FIELD_WIDTH,
        field_h = full::constants::FIELD_HEIGHT,
        noise_opacity = colors.noise_opacity,
        line = colors.line,
        art = full::Page::art_svg(face, pictures, device_size),
        title_bar = full::Page::bar_svg(
            face,
            full::constants::TITLE_Y,
            full::constants::TITLE_HEIGHT,
            "title-clip"
        ),
        mana = full::Page::mana_svg(face, pictures),
        type_bar = full::Page::bar_svg(
            face,
            full::constants::TYPE_Y,
            full::constants::TYPE_HEIGHT,
            "type-clip"
        ),
        plate = full::Page::plate_svg(face),
        credits = full::Page::credits_svg(face),
    )
}

// no test_usage necessary
