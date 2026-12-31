use gpui::{AnyElement, IntoElement, ParentElement, Styled, SvgRenderer, div, px, rgba};

use crate::cards;

pub fn element(plate: &cards::CostPlate, renderer: &SvgRenderer, scale_factor: f32) -> AnyElement {
    let width = plate.width;
    let padding = width * cards::COST_PLATE_PADDING_RATIO;
    let icon_diameter = width * cards::COST_PLATE_ICON_RATIO;
    let height = padding.mul_add(2.0, icon_diameter);
    let top = -(height + cards::COST_PLATE_ABOVE_GAP);
    let icons: Vec<AnyElement> = plate
        .mana_symbols
        .iter()
        .map(|symbol| {
            cards::ManaSymbolIcon {
                symbol: symbol.clone(),
                diameter: icon_diameter,
            }
            .element(renderer, scale_factor)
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
