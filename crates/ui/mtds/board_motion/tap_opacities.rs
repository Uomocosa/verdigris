use crate::BoardMotion;
use crate::TapMotion;

#[must_use]
pub fn tap_opacities(tap: &TapMotion, elapsed_ms: u32) -> (f32, f32) {
    let grey = BoardMotion::grey_at(tap, elapsed_ms);
    let progress = if tap.grey_to >= tap.grey_from {
        grey
    } else {
        1.0 - grey
    };
    let to = ((progress - 0.4) / 0.2).clamp(0.0, 1.0);
    let from = if progress < 0.6 {
        1.0
    } else {
        ((0.8 - progress) / 0.2).clamp(0.0, 1.0)
    };
    (from, to)
}

#[cfg(test)]
mod tests {
    use crate::BoardMotion;
    use crate::TapMotion;
    use crate::layout;
    use crate::testing;

    use super::tap_opacities;

    #[test]
    fn test_usage() {
        fn tap(grey_from: f32, grey_to: f32) -> TapMotion {
            let card =
                testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
            TapMotion {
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
                grey_from,
                grey_to,
                to_members: Vec::new(),
                to_slot_index: 0,
                to_slot_count: 1,
                delay_ms: 0,
                duration_ms: 160,
            }
        }
        for tap in [tap(0.0, 1.0), tap(1.0, 0.0)] {
            for elapsed in (0..=160).step_by(8) {
                let (from, to) = tap_opacities(&tap, elapsed);
                assert!(
                    (from - 1.0).abs() < 0.001 || (to - 1.0).abs() < 0.001,
                    "elapsed {elapsed}: from {from} to {to}"
                );
            }
        }
        assert_eq!(tap_opacities(&tap(0.0, 1.0), 0), (1.0, 0.0));
        assert_eq!(tap_opacities(&tap(0.0, 1.0), 160), (0.0, 1.0));
        assert_eq!(tap_opacities(&tap(1.0, 0.0), 0), (1.0, 0.0));
        assert_eq!(tap_opacities(&tap(1.0, 0.0), 160), (0.0, 1.0));
        assert_eq!(BoardMotion::tap_opacities(&tap(0.0, 1.0), 80).1, 1.0);
    }
}
