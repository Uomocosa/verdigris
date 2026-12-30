use gpui::{AnyElement, SvgRenderer};

use crate::BoardMotion;
use crate::BoardView;
use crate::PileMember;
use crate::ZoneKind;
use crate::cards;

pub fn pile_members_layer(
    members: &[PileMember],
    progress: f32,
    cache: &cards::CardImageCache,
    scale_factor: f32,
    renderer: &SvgRenderer,
) -> Vec<AnyElement> {
    members
        .iter()
        .map(|member| {
            let rect = BoardMotion::lerp_rect(member.from_rect, member.to_rect, progress);
            BoardView::card_layer(
                &member.card,
                ZoneKind::Battlefield,
                rect,
                member.angle_degrees,
                0,
                member.to_rect.width,
                cache,
                scale_factor,
                renderer,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::SvgRenderer;

    use crate::PileMember;
    use crate::cards::CardImageCache;
    use crate::layout;
    use crate::testing;

    use super::pile_members_layer;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let rect = layout::Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let members = vec![PileMember {
            card: card.clone(),
            from_rect: rect,
            to_rect: rect,
            angle_degrees: 0.0,
            slot_index: 0,
        }];
        let layers = pile_members_layer(
            &members,
            0.5,
            &CardImageCache::offline(),
            1.0,
            &SvgRenderer::new(Arc::new(())),
        );
        assert_eq!(layers.len(), 1);
        assert_eq!(card.name(), "Forest");
    }
}
