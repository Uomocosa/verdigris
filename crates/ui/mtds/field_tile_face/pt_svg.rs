use crate::cards;
use crate::layout;

pub fn pt_svg(face: &cards::FieldTileFace) -> String {
    let Some(text) = face.power_toughness.as_deref() else {
        return String::new();
    };
    let escaped =
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let width = layout::PREFERRED_FIELD_TILE_WIDTH;
    let height = layout::PREFERRED_FIELD_TILE_HEIGHT;
    let inset = cards::FIELD_PADDING_PX + cards::FIELD_RIM_PX;
    let rim = cards::FIELD_RIM_PX;
    let box_width = width * cards::FIELD_PT_WIDTH_RATIO;
    let box_height = width * cards::FIELD_PT_HEIGHT_RATIO;
    let box_x = width - inset - box_width;
    let box_y = height - inset - box_height;
    let radius = rim.mul_add(-0.5, width * cards::PT_RADIUS_RATIO);
    let hex = |value: u32| format!("#{value:06x}");
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{radius}\" \
         fill=\"{}\" stroke=\"{}\" stroke-width=\"{rim}\"/>\
         <text x=\"{}\" y=\"{}\" font-family=\"Inter\" font-size=\"{}\" font-weight=\"700\" \
         fill=\"{}\" text-anchor=\"middle\" dominant-baseline=\"central\">{escaped}</text>",
        rim.mul_add(0.5, box_x),
        rim.mul_add(0.5, box_y),
        box_width - rim,
        box_height - rim,
        hex(cards::PARCHMENT_FROM),
        hex(cards::FRAME_FILL),
        box_width.mul_add(0.5, box_x),
        box_height.mul_add(0.5, box_y),
        width * cards::FIELD_PT_TEXT_RATIO,
        hex(face.power_toughness_color)
    )
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::pt_svg;

    #[test]
    fn test_usage() {
        let face =
            cards::FieldTileFace::from(&PreviewCard::new((GRIZZLY_BEARS.definition)()).build());
        let svg = pt_svg(&face);
        assert!(svg.contains("2/2"));
        assert!(svg.contains("stroke-width=\"2\""));
    }
}
