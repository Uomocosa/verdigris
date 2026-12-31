use gpui::{AnyElement, IntoElement, ParentElement, Styled, SvgRenderer, div};

use crate::BoardView;
use crate::cards;

pub fn motion_child(
    view: &BoardView,
    elapsed_ms: u32,
    scale_factor: f32,
    cache: &cards::CardImageCache,
    renderer: &SvgRenderer,
) -> AnyElement {
    if view.motion.is_empty() {
        return div().into_any_element();
    }
    div()
        .absolute()
        .inset_0()
        .child(BoardView::motion_overlay(
            &view.motion,
            elapsed_ms,
            &view.motion_layout,
            scale_factor,
            cache,
            renderer,
        ))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::SvgRenderer;

    use super::motion_child;
    use crate::BoardView;
    use crate::EngineHost;
    use crate::cards;

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let cache = cards::CardImageCache::offline();
        let renderer = SvgRenderer::new(Arc::new(()));
        motion_child(&view, 0, 1.0, &cache, &renderer);
        assert_eq!(view.motion.flights.len(), 0);
    }
}
