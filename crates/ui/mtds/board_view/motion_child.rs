use std::rc::Rc;
use std::time::Duration;

use gpui::{Animation, AnimationExt, AnyElement, IntoElement, ParentElement, Styled, div};

use crate::BoardView;
use crate::cards::{CardImageCache, TiltedImage};

pub fn motion_child(view: &BoardView, scale_factor: f32, cache: CardImageCache) -> AnyElement {
    if view.motion.is_empty() {
        return div().into_any_element();
    }
    let total = view.motion.total_ms();
    let base_elapsed = view.motion_start.map_or(0, |start| {
        u32::try_from(start.elapsed().as_millis()).unwrap_or(u32::MAX)
    });
    let motion = Rc::new(view.motion.clone());
    let total_f32 = f32::from(u16::try_from(total).unwrap_or(u16::MAX));
    let generation = motion.generation;
    div()
        .absolute()
        .inset_0()
        .with_animation(
            ("board-motion", generation),
            Animation::new(Duration::from_millis(u64::from(total))),
            move |_element, delta| {
                let span = TiltedImage::whole_number(delta * total_f32);
                let elapsed = base_elapsed.saturating_add(span);
                div().absolute().inset_0().child(BoardView::motion_overlay(
                    &motion,
                    elapsed,
                    scale_factor,
                    &cache,
                ))
            },
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::motion_child;
    use crate::BoardView;
    use crate::EngineHost;
    use crate::cards::CardImageCache;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        motion_child(&view, 1.0, CardImageCache::offline());
        assert_eq!(view.motion.flights.len(), 0);
    }
}
