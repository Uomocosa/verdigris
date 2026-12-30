use crate::BoardMotion;

use crate::TAP_MS;
use crate::TapMotion;

#[must_use]
pub fn angle_at(tap: &TapMotion, elapsed_ms: u32) -> f32 {
    let t = BoardMotion::local_t(elapsed_ms, tap.delay_ms, TAP_MS);
    let eased = BoardMotion::ease_out(t);
    let angle = tap.angle_from.mul_add(1.0 - eased, tap.angle_to * eased);
    angle.round()
}

#[cfg(test)]
mod tests {
    use crate::TapMotion;
    use crate::layout;
    use crate::testing;

    use crate::BoardMotion;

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
        assert_eq!(BoardMotion::angle_at(&tap, 0), 0.0);
        assert_eq!(BoardMotion::angle_at(&tap, 160), 12.0);
        assert_eq!(BoardMotion::angle_at(&tap, 80), 9.0);
    }
}
