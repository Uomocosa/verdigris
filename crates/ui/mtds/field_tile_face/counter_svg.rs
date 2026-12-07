use crate::cards;
use crate::layout;

pub fn counter_svg(face: &cards::FieldTileFace, counter_width: f32, counter_height: f32) -> String {
    if face.counter_labels.is_empty() {
        return String::new();
    }
    let text = face
        .counter_labels
        .iter()
        .map(|counter| format!("{} ×{}", counter.label, counter.amount))
        .collect::<Vec<_>>()
        .join(", ");
    let escaped =
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let inset = cards::FIELD_PADDING_PX + cards::FIELD_RIM_PX;
    let name_height = layout::PREFERRED_FIELD_TILE_WIDTH * cards::FIELD_NAME_BAR_RATIO;
    let plate_width = counter_width + 8.0;
    let plate_height = counter_height + 4.0;
    let plate_x = layout::PREFERRED_FIELD_TILE_WIDTH - inset - 2.0 - plate_width;
    let plate_y = inset + name_height + 2.0;
    let plate_color = cards::COUNTER_PLATE;
    format!(
        "<rect x=\"{plate_x}\" y=\"{plate_y}\" width=\"{plate_width}\" height=\"{plate_height}\" \
         rx=\"4\" fill=\"#{:06x}\" fill-opacity=\"{:.3}\"/>\
         <text x=\"{}\" y=\"{}\" font-family=\"Inter\" font-size=\"{}\" font-weight=\"700\" \
         fill=\"#ffffff\" dominant-baseline=\"central\">{escaped}</text>",
        plate_color >> 8,
        f32::from(u8::try_from(plate_color & 0xff).unwrap_or(u8::MAX)) / 255.0,
        plate_x + 4.0,
        plate_height.mul_add(0.5, plate_y),
        cards::CARD_REFERENCE_WIDTH * cards::COUNTER_TEXT_RATIO
    )
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::counter_svg;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)())
            .with_counter(PLUS_ONE_PLUS_ONE, 2)
            .build();
        let face = cards::FieldTileFace::from(&card);
        let svg = counter_svg(&face, 48.0, 12.0);
        assert!(svg.contains("+1/+1 ×2"));
        assert!(svg.contains("#ffffff"));
    }
}
