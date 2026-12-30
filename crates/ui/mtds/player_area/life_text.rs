use std::time::Duration;

use gpui::{Animation, AnimationExt, AnyElement, IntoElement, ParentElement, div};

use crate::BoardMotion;
use crate::cards;
use crate::views;
use crate::{LIFE_MS, LifeMotion};

pub fn life_text(area: &views::PlayerArea) -> AnyElement {
    area.life_from.filter(|from| *from != area.life).map_or_else(
        || div().child(format!("{}", area.life)).into_any_element(),
        |from| {
            let motion = LifeMotion {
                player: area.player,
                from,
                to: area.life,
                delay_ms: 0,
            };
            let life_ms = f32::from(u16::try_from(LIFE_MS).unwrap_or(u16::MAX));
            div()
                .with_animation(
                    format!("life-count-{from}-{}", area.life),
                    Animation::new(Duration::from_millis(u64::from(LIFE_MS))),
                    move |element, delta| {
                        let elapsed = cards::TiltedImage::whole_number(delta * life_ms);
                        element.child(format!("{}", BoardMotion::life_at(&motion, elapsed)))
                    },
                )
                .into_any_element()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::life_text;
    use crate::testing;

    #[test]
    fn test_usage() {
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let mut area = testing::player_area_for_preview(&snapshot);
        life_text(&area);
        area.life_from = Some(17);
        area.life = 20;
        life_text(&area);
        assert_eq!(area.life_from, Some(17));
    }
}
