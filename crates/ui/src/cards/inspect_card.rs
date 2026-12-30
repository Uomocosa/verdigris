use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::CardSnapshot;
use crate::cards;

#[derive(IntoElement)]
pub struct InspectCard {
    pub card: CardSnapshot,
    pub width: f32,
}

impl From<&CardSnapshot> for InspectCard {
    fn from(card: &CardSnapshot) -> Self {
        Self {
            card: card.clone(),
            width: cards::INSPECT_CARD_WIDTH,
        }
    }
}

#[atomic_delegates]
impl RenderOnce for InspectCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, RwLock};

    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;
    use verdigris_rule_engine::testing::LLANOWAR_ELVES;

    use crate::cards;
    use crate::testing::card_snapshot_for_preview;
    use crate::testing::{self, CardPreviewState, PreviewCard, PreviewElement};

    use super::InspectCard;

    #[test]
    fn inspect_card_ui_png_preview() {
        let config = testing::preview_config(1200, 760);
        let credited = tempfile::tempdir().unwrap();
        let image = cards::FetchedCardImage {
            id: "llanowar-elves-id".to_owned(),
            artist: Some("D. J. Cleland-Hura".to_owned()),
            printed: None,
            normal: Vec::new(),
            art_crop: Vec::new(),
        };
        let mut saved = cards::CardImageManifest::default();
        saved.record_fetch("Llanowar Elves", &image, 0);
        saved.save(credited.path());
        let manifest = Arc::new(RwLock::new(cards::CardImageManifest::from(credited.path())));
        let elves_with_artist = PreviewElement {
            label: "artist credited".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let cache = cards::CardImageCache {
                    cache_dir: Some(credited.path().to_path_buf()),
                    manifest: Arc::clone(&manifest),
                    ..cards::CardImageCache::offline()
                };
                cx.set_global(cache);
                InspectCard {
                    card: PreviewCard::new((LLANOWAR_ELVES.definition)()).build(),
                    width: cards::INSPECT_CARD_WIDTH,
                }
                .into_any_element()
            }),
        };
        let elves_without_artist = PreviewElement {
            label: "artist absent".to_owned(),
            build: Box::new(|cx: &mut App| {
                cx.set_global(cards::CardImageCache::offline());
                InspectCard {
                    card: PreviewCard::new((LLANOWAR_ELVES.definition)()).build(),
                    width: cards::INSPECT_CARD_WIDTH,
                }
                .into_any_element()
            }),
        };
        let scene = testing::preview_scene(
            "inspect_card",
            Kind::Component,
            vec![elves_with_artist, elves_without_artist],
        );
        scene.run(&config).expect("inspect card PNG previews");
    }

    #[test]
    fn test_usage() {
        let card = card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let view = InspectCard {
            card,
            width: cards::INSPECT_CARD_WIDTH,
        };
        assert_eq!(view.card.name(), "Grizzly Bears");
        assert_eq!(view.width, cards::INSPECT_CARD_WIDTH);
        assert_eq!(
            InspectCard::from(&view.card).width,
            cards::INSPECT_CARD_WIDTH
        );
    }
}
