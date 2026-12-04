use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgba};

use crate::cards;

pub fn element(plate: &cards::CostPlate) -> AnyElement {
    let width = plate.width;
    let padding = width * cards::COST_PLATE_PADDING_RATIO;
    let icon_diameter = width * cards::COST_PLATE_ICON_RATIO;
    let height = padding.mul_add(2.0, icon_diameter);
    let name_bar_top = width * (cards::FRAME_PADDING_RATIO + cards::RIM_WIDTH_RATIO);
    let top = height.mul_add(cards::COST_PLATE_OVERLAP - 1.0, name_bar_top);
    let icons: Vec<AnyElement> = plate
        .mana_symbols
        .iter()
        .map(|symbol| {
            cards::ManaSymbolIcon {
                symbol: *symbol,
                diameter: icon_diameter,
            }
            .element()
        })
        .collect();
    div()
        .absolute()
        .left(px(width * cards::COST_PLATE_LEFT_RATIO))
        .top(px(top))
        .h(px(height))
        .px(px(padding))
        .rounded(px(height * 0.5))
        .bg(rgba(cards::COST_PLATE))
        .flex()
        .items_center()
        .gap(px(width * 0.01))
        .children(icons)
        .into_any_element()
}

// no test_usage necessary
