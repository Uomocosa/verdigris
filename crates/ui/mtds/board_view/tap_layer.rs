use gpui::{AnyElement, IntoElement, ParentElement, Styled, SvgRenderer, div, px};

use crate::BoardLayout;
use crate::BoardMotion;
use crate::BoardView;
use crate::TapMotion;
use crate::cards;

pub fn tap_layer(
    tap: &TapMotion,
    elapsed_ms: u32,
    layout: &BoardLayout,
    cache: &cards::CardImageCache,
    scale_factor: f32,
    renderer: &SvgRenderer,
) -> Vec<AnyElement> {
    let rect = BoardMotion::tap_rect_at(tap, elapsed_ms);
    let angle = BoardMotion::angle_at(tap, elapsed_ms);
    let (from_opacity, to_opacity) = BoardMotion::tap_opacities(tap, elapsed_ms);
    let progress = BoardMotion::ease_out(BoardMotion::local_t(
        elapsed_ms,
        tap.delay_ms,
        tap.duration_ms,
    ));
    let landed = elapsed_ms >= tap.delay_ms.saturating_add(tap.duration_ms);
    let centre_x = rect.width.mul_add(0.5, rect.x);
    let centre_y = rect.height.mul_add(0.5, rect.y);
    let (rotated_width, rotated_height) =
        cards::TiltedImage::rotated_bounds(rect.width, rect.height, angle);
    let box_height = rotated_height.max(rect.height);
    let below: Vec<_> = tap
        .to_members
        .iter()
        .filter(|member| member.slot_index < tap.to_slot_index)
        .cloned()
        .collect();
    let above: Vec<_> = tap
        .to_members
        .iter()
        .filter(|member| member.slot_index > tap.to_slot_index)
        .cloned()
        .collect();
    let mut layers = BoardView::pile_members_layer(&below, progress, cache, scale_factor, renderer);
    let subject = div()
        .absolute()
        .left(px(rotated_width.mul_add(-0.5, centre_x)))
        .top(px(box_height.mul_add(-0.5, centre_y)))
        .relative()
        .w(px(rotated_width))
        .h(px(box_height))
        .child(cards::BattlefieldCard::shadow_visual(
            &tap.to_card,
            rect.width,
            rect.height,
            tap.to_rect.width,
            angle,
            cache,
            scale_factor,
        ))
        .child(BoardView::with_opacity(
            cards::BattlefieldCard::face_visual(
                &tap.from_card,
                rect.width,
                rect.height,
                tap.to_rect.width,
                angle,
                cache,
                scale_factor,
            ),
            from_opacity,
        ))
        .child(BoardView::with_opacity(
            cards::BattlefieldCard::face_visual(
                &tap.to_card,
                rect.width,
                rect.height,
                tap.to_rect.width,
                angle,
                cache,
                scale_factor,
            ),
            to_opacity,
        ))
        .into_any_element();
    layers.push(subject);
    layers.extend(BoardView::pile_members_layer(
        &above,
        progress,
        cache,
        scale_factor,
        renderer,
    ));
    let badge_count =
        BoardMotion::pile_badge_count(tap.to_members.len(), tap.to_slot_count, landed);
    if let Some(badge) = BoardView::pile_badge_layer(
        &tap.to_members,
        progress,
        rect,
        tap.to_slot_index,
        badge_count,
        layout,
    ) {
        layers.push(badge);
    }
    layers
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::SvgRenderer;

    use crate::BoardLayout;
    use crate::TapMotion;
    use crate::cards::CardImageCache;
    use crate::layout;
    use crate::testing;

    use super::tap_layer;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let tap = TapMotion {
            from_card: card.clone(),
            to_card: card,
            seat: 0,
            from_rect: layout::Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            to_rect: layout::Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            angle_from: 0.0,
            angle_to: 12.0,
            grey_from: 0.0,
            grey_to: 1.0,
            to_members: Vec::new(),
            to_slot_index: 0,
            to_slot_count: 1,
            delay_ms: 0,
            duration_ms: 160,
        };
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let layers = tap_layer(
            &tap,
            80,
            &layout,
            &CardImageCache::offline(),
            1.0,
            &SvgRenderer::new(Arc::new(())),
        );
        assert_eq!(layers.len(), 1);
        assert_eq!(tap.angle_to, 12.0);
    }
}
