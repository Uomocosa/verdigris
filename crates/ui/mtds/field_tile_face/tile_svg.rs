use crate::cards;
use crate::layout;

pub fn tile_svg(
    face: &cards::FieldTileFace,
    has_art: bool,
    counter_width: f32,
    counter_height: f32,
) -> String {
    let escape = |value: &str| {
        value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
    };
    let hex = |value: u32| format!("#{value:06x}");
    let width = layout::PREFERRED_FIELD_TILE_WIDTH;
    let height = layout::PREFERRED_FIELD_TILE_HEIGHT;
    let inset = cards::FIELD_PADDING_PX + cards::FIELD_RIM_PX;
    let inner = width - inset - inset;
    let name_height = width * cards::FIELD_NAME_BAR_RATIO;
    let art_height = height - inset - inset - name_height;
    let rim = cards::FIELD_RIM_PX;
    let frame_radius = rim.mul_add(-0.5, width * cards::FIELD_FRAME_CORNER_RATIO);
    let bar_border = inner * cards::RIM_WIDTH_RATIO;
    let bar_x = bar_border.mul_add(0.5, inset);
    let bar_y = bar_x;
    let bar_width = inner - bar_border;
    let bar_height = name_height - bar_border;
    let art_y = inset + name_height;
    let name_x = inner.mul_add(0.04, inset + bar_border);
    let name_y = name_height.mul_add(0.5, inset);
    let art = if has_art {
        format!(
            "<image x=\"{inset}\" y=\"{art_y}\" width=\"{inner}\" height=\"{art_height}\" \
             preserveAspectRatio=\"xMidYMid slice\" xlink:href=\"art\" clip-path=\"url(#art)\"/>"
        )
    } else {
        format!(
            "<rect x=\"{inset}\" y=\"{art_y}\" width=\"{inner}\" height=\"{art_height}\" \
             rx=\"{rim}\" fill=\"{}\"/>",
            hex(face.tint)
        )
    };
    let counter = face.counter_svg(counter_width, counter_height);
    let power_toughness = face.pt_svg();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
         width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\
         <defs>\
           <linearGradient id=\"bar\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\
             <stop offset=\"0\" stop-color=\"{}\"/>\
             <stop offset=\"1\" stop-color=\"{}\"/>\
           </linearGradient>\
           <clipPath id=\"art\"><rect x=\"{inset}\" y=\"{art_y}\" width=\"{inner}\" \
             height=\"{art_height}\" rx=\"{rim}\"/></clipPath>\
         </defs>\
         <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{frame_radius}\" \
           fill=\"{}\" stroke=\"{}\" stroke-width=\"{rim}\"/>\
         <rect x=\"{bar_x}\" y=\"{bar_y}\" width=\"{bar_width}\" height=\"{bar_height}\" \
           rx=\"{}\" fill=\"url(#bar)\" stroke=\"{}\" stroke-width=\"{bar_border}\"/>\
         <text x=\"{name_x}\" y=\"{name_y}\" font-family=\"Cinzel\" font-size=\"{}\" \
           font-weight=\"400\" fill=\"{}\" dominant-baseline=\"central\">{}</text>\
         {art}{counter}{power_toughness}\
         </svg>",
        hex(cards::PARCHMENT_FROM),
        hex(cards::PARCHMENT_TO),
        rim * 0.5,
        rim * 0.5,
        width - rim,
        height - rim,
        hex(cards::FRAME_FILL),
        hex(face.tint),
        bar_height * 0.5,
        hex(face.tint),
        width * cards::FIELD_NAME_TEXT_RATIO,
        hex(cards::INK),
        escape(&face.name)
    )
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::tile_svg;

    #[test]
    fn test_usage() {
        let face =
            cards::FieldTileFace::from(&PreviewCard::new((GRIZZLY_BEARS.definition)()).build());
        let svg = tile_svg(&face, true, 50.0, 12.0);
        assert!(svg.contains("Grizzly Bears"));
        assert!(svg.contains("preserveAspectRatio=\"xMidYMid slice\""));
        assert!(svg.contains("2/2"));
    }
}
