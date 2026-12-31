use std::path::PathBuf;

use mirrorworks::{EmbeddedFiles, Pictures, Shape};

use crate::cards::{self, CardImageCache, CardImageKind};
use crate::{CardView, CardVisibility};

pub fn try_from_card(card: &CardView, cache: &CardImageCache) -> Option<cards::CardPicture> {
    if card.visibility != CardVisibility::Front {
        return None;
    }
    let name = card.name().to_owned();
    let art_path = cache.path_for(&name, CardImageKind::ArtCrop);
    if !EmbeddedFiles::exists(&art_path) {
        cache.request(&name);
    }
    let printed = cache.printed(&name);
    let printed_lines: Vec<String> = printed.as_ref().map_or_else(
        || cards::CardPicture::rules_text(card),
        |data| data.oracle_text.lines().map(str::to_owned).collect(),
    );
    let pictures = Pictures {
        art_jpeg: cards::CardPicture::art_jpeg(&art_path).or_else(|| cache.art_bytes(&name)),
        set_symbol_svg: printed.as_ref().and_then(|data| data.set_symbol_svg.clone()),
        mana_symbols_dir: PathBuf::from(cards::SYMBOL_ASSET_DIR),
    };
    Some(cards::CardPicture {
        battlefield_face: cards::CardPicture::face_for(
            card,
            Shape::Battlefield,
            printed.as_ref(),
            &printed_lines,
        ),
        full_face: cards::CardPicture::face_for(
            card,
            Shape::Full,
            printed.as_ref(),
            &printed_lines,
        ),
        pictures,
    })
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS};

    use crate::cards::CardImageCache;
    use crate::testing::PreviewCard;

    use super::try_from_card;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let picture = try_from_card(&card, &CardImageCache::offline()).expect("front card");
        assert_eq!(picture.full_face.name, "Grizzly Bears");
        assert!(picture.pictures.art_jpeg.is_some(), "committed art is read");
        let forest = PreviewCard::new((FOREST.definition)()).build();
        let picture = try_from_card(&forest, &CardImageCache::offline()).expect("forest");
        assert_eq!(picture.full_face.rules_text[0].words, "({T}: Add {G}.)");
    }
}
