use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

use crate::BoardView;
use crate::CardSnapshot;
use crate::CardVisibility;
use crate::ZoneKind;
use crate::cards;
use crate::layout;
use crate::views;

pub fn card_layer(
    card: &CardSnapshot,
    zone: ZoneKind,
    rect: layout::Rect,
    cache: &cards::CardImageCache,
    scale_factor: f32,
) -> AnyElement {
    if card.visibility != CardVisibility::Front {
        let radius = BoardView::corner_for(zone, rect.width);
        return div()
            .w(px(rect.width))
            .h(px(rect.height))
            .rounded(px(radius))
            .overflow_hidden()
            .child(views::CountStack::back_layer(
                radius,
                rect.width,
                rect.height,
                scale_factor,
            ))
            .into_any_element();
    }
    match zone {
        ZoneKind::Battlefield => {
            BoardView::battlefield_picture(card, rect, 0.0, cache, scale_factor)
        }
        _ => BoardView::full_picture(card, rect, cache, scale_factor),
    }
}

// no test_usage necessary
