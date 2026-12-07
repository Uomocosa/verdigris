use crate::CardSnapshot;
use crate::cards::{self, CardImageCache, CardImageKind, FieldTileFace};

pub fn from_card(card: &CardSnapshot, cache: &CardImageCache) -> FieldTileFace {
    let name = card.name().to_owned();
    let art_path = cache.path_for(&name, CardImageKind::ArtCrop);
    if !art_path.exists() {
        cache.request(&name);
    }
    FieldTileFace {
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
        art_path,
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::cards::CardImageCache;
    use crate::testing::PreviewCard;

    use super::from_card;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let face = from_card(&card, &CardImageCache::offline());
        assert_eq!(face.name, "Grizzly Bears");
        assert!(face.art_path.ends_with("grizzly_bears__art_crop.jpg"));
    }
}
