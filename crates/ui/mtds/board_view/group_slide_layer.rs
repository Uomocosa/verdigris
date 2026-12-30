use gpui::{
    AnyElement, FontWeight, IntoElement, ParentElement, Styled, SvgRenderer, div, px, rgb, rgba,
};

use crate::BoardLayout;
use crate::BoardMotion;
use crate::BoardView;
use crate::SlideMotion;
use crate::cards;
use crate::constants;
use crate::layout;
use crate::views::{BADGE_BACKGROUND, CREAM_TEXT};

pub fn group_slide_layer(
    slide: &SlideMotion,
    elapsed_ms: u32,
    layout: &BoardLayout,
    cache: &cards::CardImageCache,
    scale_factor: f32,
    renderer: &SvgRenderer,
) -> Vec<AnyElement> {
    let mut layers: Vec<AnyElement> = Vec::new();
    let t = BoardMotion::local_t(elapsed_ms, slide.delay_ms, slide.duration_ms);
    let eased = BoardMotion::ease_out(t);
    let mut first_rect: Option<layout::Rect> = None;
    for member in &slide.members {
        let member_rect = BoardMotion::lerp_rect(member.from_rect, member.to_rect, eased);
        if first_rect.is_none() {
            first_rect = Some(member_rect);
        }
        layers.push(BoardView::card_layer(
            &member.card,
            slide.zone,
            member_rect,
            slide.angle_degrees,
            0,
            member.to_rect.width,
            cache,
            scale_factor,
            renderer,
        ));
    }
    if slide.members.len() >= 3
        && let Some(first) = first_rect
    {
        let (back_width, _) = layout.field_card_size(layout::FieldRow::Lands);
        let unit = first.width / back_width;
        layers.push(
            div()
                .absolute()
                .left(px(12.0_f32.mul_add(-unit, first.x)))
                .top(px(6.0_f32.mul_add(-unit, first.y)))
                .h(px(20.0 * unit))
                .rounded(px(5.0 * unit))
                .bg(rgba(BADGE_BACKGROUND))
                .border(px(unit))
                .border_color(rgb(constants::BRASS))
                .px(px(6.0 * unit))
                .flex()
                .items_center()
                .font_family("Inter")
                .font_weight(FontWeight::BOLD)
                .text_size(px(12.0 * unit))
                .text_color(rgb(CREAM_TEXT))
                .child(format!("\u{00d7}{}", slide.members.len()))
                .into_any_element(),
        );
    }
    layers
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::SvgRenderer;

    use crate::BoardLayout;
    use crate::SlideMember;
    use crate::SlideMotion;
    use crate::ZoneKind;
    use crate::cards::CardImageCache;
    use crate::layout;
    use crate::testing;

    use super::group_slide_layer;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let rect = layout::Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let slide = SlideMotion {
            card: card.clone(),
            zone: ZoneKind::Battlefield,
            seat: 0,
            from_rect: rect,
            to_rect: rect,
            angle_degrees: 0.0,
            pile_count: 0,
            members: vec![
                SlideMember {
                    card: card.clone(),
                    from_rect: rect,
                    to_rect: rect,
                },
                SlideMember {
                    card: card.clone(),
                    from_rect: rect,
                    to_rect: rect,
                },
                SlideMember {
                    card,
                    from_rect: rect,
                    to_rect: rect,
                },
            ],
            delay_ms: 0,
            duration_ms: 200,
        };
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let layers = group_slide_layer(
            &slide,
            100,
            &layout,
            &CardImageCache::offline(),
            1.0,
            &SvgRenderer::new(Arc::new(())),
        );
        assert_eq!(layers.len(), 4);
    }
}
