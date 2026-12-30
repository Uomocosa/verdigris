use gpui::{AnyElement, IntoElement, ParentElement, Styled, SvgRenderer, div, px, rgb};
use mirrorworks::Shape;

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
    angle_degrees: f32,
    pile_count: usize,
    picture_width: f32,
    cache: &cards::CardImageCache,
    scale_factor: f32,
    renderer: &SvgRenderer,
) -> AnyElement {
    if pile_count > 0 && (zone == ZoneKind::Graveyard || zone == ZoneKind::Library) {
        return BoardView::pile_layer(
            card,
            zone,
            rect,
            pile_count,
            picture_width,
            cache,
            scale_factor,
        );
    }
    if card.visibility != CardVisibility::Front {
        let radius = BoardView::corner_for(zone, rect.width);
        return div()
            .absolute()
            .left(px(rect.x))
            .top(px(rect.y))
            .w(px(rect.width))
            .h(px(rect.height))
            .rounded(px(radius))
            .overflow_hidden()
            .border(px(1.0))
            .border_color(rgb(views::CARD_BORDER))
            .child(views::CountStack::back_layer(
                radius,
                rect.width,
                rect.height,
                scale_factor,
            ))
            .into_any_element();
    }
    if zone == ZoneKind::Battlefield {
        let visual = cards::BattlefieldCard::visual(
            card,
            rect.width,
            rect.height,
            picture_width,
            angle_degrees,
            cache,
            scale_factor,
        );
        let (rotated_width, rotated_height) =
            cards::TiltedImage::rotated_bounds(rect.width, rect.height, angle_degrees);
        let box_height = rotated_height.max(rect.height);
        div()
            .absolute()
            .left(px(
                rotated_width.mul_add(-0.5, rect.width.mul_add(0.5, rect.x))
            ))
            .top(px(
                box_height.mul_add(-0.5, rect.height.mul_add(0.5, rect.y))
            ))
            .child(visual)
            .into_any_element()
    } else {
        let width_px = cards::TiltedImage::whole_number(picture_width * scale_factor).max(1);
        let source = cards::CardPicture::try_from_card(card, cache)
            .and_then(|picture| picture.picture(Shape::Full, width_px));
        let mut layer = div()
            .absolute()
            .left(px(rect.x))
            .top(px(rect.y))
            .relative()
            .w(px(rect.width))
            .h(px(rect.height))
            .rounded(px(BoardView::corner_for(zone, rect.width)))
            .shadow(cards::CardPicture::actionable_shadows(card, rect.width));
        if let Some(source) = source {
            layer = layer.child(cards::TiltedImage {
                source,
                degrees: angle_degrees,
                width: rect.width,
                height: rect.height,
            });
        }
        let symbols = card.cost_now.clone().unwrap_or_else(|| card.mana_cost());
        if !symbols.is_empty() {
            layer = layer.child(
                cards::CostPlate {
                    width: rect.width,
                    mana_symbols: symbols,
                }
                .element(renderer, scale_factor),
            );
        }
        layer.into_any_element()
    }
}

// no test_usage necessary
