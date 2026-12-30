use crate::BoardMotion;

use crate::SlideMotion;
use crate::layout;

#[must_use]
pub fn slide_rect_at(slide: &SlideMotion, elapsed_ms: u32) -> layout::Rect {
    let t = BoardMotion::local_t(elapsed_ms, slide.delay_ms, slide.duration_ms);
    BoardMotion::lerp_rect(slide.from_rect, slide.to_rect, BoardMotion::ease_out(t))
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;
    use crate::{SlideMotion, ZoneKind};

    use crate::BoardMotion;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let slide = SlideMotion {
            card,
            zone: ZoneKind::Battlefield,
            seat: 0,
            from_rect: layout::Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            to_rect: layout::Rect {
                x: 100.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            angle_degrees: 0.0,
            pile_count: 0,
            members: Vec::new(),
            delay_ms: 0,
            duration_ms: 200,
        };
        assert_eq!(BoardMotion::slide_rect_at(&slide, 0).x, 0.0);
        assert_eq!(BoardMotion::slide_rect_at(&slide, 200).x, 100.0);
        assert_eq!(BoardMotion::slide_rect_at(&slide, 100).x, 75.0);
    }
}
