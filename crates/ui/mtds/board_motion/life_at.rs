use crate::{BoardMotion, LIFE_MS, LifeMotion};

use crate::cards;

#[must_use]
pub fn life_at(motion: &LifeMotion, elapsed_ms: u32) -> i32 {
    let t = BoardMotion::local_t(elapsed_ms, motion.delay_ms, LIFE_MS);
    let eased = BoardMotion::ease_out(t);
    let span = motion.to.checked_sub(motion.from).unwrap_or(i32::MAX);
    let span_f = f32::from(i16::try_from(span).unwrap_or(i16::MAX));
    let steps_f = span_f * eased;
    let steps = if steps_f >= 0.0 {
        i32::try_from(cards::TiltedImage::whole_number(steps_f)).unwrap_or(i32::MAX)
    } else {
        i32::checked_sub(
            0,
            i32::try_from(cards::TiltedImage::whole_number(-steps_f)).unwrap_or(i32::MAX),
        )
        .unwrap_or(i32::MIN)
    };
    motion.from.checked_add(steps).unwrap_or(motion.to)
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use crate::{BoardMotion, LifeMotion};

    #[test]
    fn test_usage() {
        let motion = LifeMotion {
            player: testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest)
                .entity,
            from: 20,
            to: 17,
            delay_ms: 0,
        };
        assert_eq!(BoardMotion::life_at(&motion, 0), 20);
        assert_eq!(BoardMotion::life_at(&motion, 300), 17);
        assert_eq!(BoardMotion::life_at(&motion, 150), 18);
    }
}
