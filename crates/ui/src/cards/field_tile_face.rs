use std::path::PathBuf;
use std::sync::Arc;

use atomic_delegate_macros::atomic_delegates;
use image::RgbaImage;

use crate::cards;
use crate::{CardSnapshot, CounterSnapshot};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldTileFace {
    pub name: String,
    pub tint: u32,
    pub power_toughness: Option<String>,
    pub power_toughness_color: u32,
    pub counter_labels: Vec<CounterSnapshot>,
    pub art_path: PathBuf,
}

const CARD_ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/");

impl From<&CardSnapshot> for FieldTileFace {
    fn from(card: &CardSnapshot) -> Self {
        let name = card.name().to_owned();
        let snake_name = name.to_lowercase().replace(' ', "_");
        Self {
            tint: cards::CardFrame::frame_tint(&card.colors()),
            name,
            power_toughness: card
                .is_creature()
                .then(|| card.power_toughness())
                .flatten()
                .map(|pt| format!("{}/{}", pt.power, pt.toughness)),
            power_toughness_color: if card.is_buffed() {
                cards::BUFFED_TEXT
            } else if card.is_weakened() {
                cards::WEAKENED_TEXT
            } else {
                cards::INK
            },
            counter_labels: card.counter_labels(),
            art_path: PathBuf::from(format!("{CARD_ASSET_DIR}{snake_name}__art_crop.jpg")),
        }
    }
}

#[atomic_delegates]
impl FieldTileFace {
    #[must_use]
    pub fn draw(&self, width_px: u32, height_px: u32) -> Option<RgbaImage> {}

    #[must_use]
    pub fn cached_picture(&self, width_px: u32, height_px: u32) -> Option<Arc<RgbaImage>> {}

    #[must_use]
    pub fn picture_key(&self) -> u64 {}
}

#[atomic_delegates]
impl FieldTileFace {
    pub(crate) fn draw_counter_badge(
        &self,
        target: &mut RgbaImage,
        art_x: i32,
        art_y: i32,
        inner_width: f32,
        scale: f32,
    ) {
    }

    pub(crate) fn draw_frame(
        &self,
        target: &mut RgbaImage,
        width: f32,
        height: f32,
        corner_radius: f32,
        rim: f32,
    ) {
    }

    pub(crate) fn draw_name_bar(
        &self,
        target: &mut RgbaImage,
        inset: f32,
        inner_width: f32,
        name_height: f32,
        bar_border: f32,
        text_size: f32,
    ) {
    }

    pub(crate) fn draw_art(
        &self,
        target: &mut RgbaImage,
        inset: f32,
        name_height: f32,
        inner_width: f32,
        art_height: f32,
        rim: f32,
    ) {
    }

    pub(crate) fn draw_pt(
        &self,
        target: &mut RgbaImage,
        text: &str,
        x: f32,
        y: f32,
        box_width: f32,
        box_height: f32,
        radius: f32,
        rim: f32,
        text_size: f32,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards;
    use crate::testing::PreviewCard;

    use super::FieldTileFace;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)())
            .with_counter(PLUS_ONE_PLUS_ONE, 2)
            .with_current_power_toughness(4, 4)
            .build();
        let face = FieldTileFace::from(&card);
        assert_eq!(face.name, "Grizzly Bears");
        assert_eq!(face.tint, cards::GREEN_TINT);
        assert_eq!(face.power_toughness.as_deref(), Some("4/4"));
        assert_eq!(face.power_toughness_color, cards::BUFFED_TEXT);
        assert_eq!(face.counter_labels.len(), 1);
        assert!(face.art_path.ends_with("grizzly_bears__art_crop.jpg"));
        assert!(face.draw(121, 110).expect("tile").width() > 0);
        assert!(face.cached_picture(121, 110).is_some());
        assert_ne!(face.picture_key(), 0);
    }
}
