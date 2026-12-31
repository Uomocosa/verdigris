use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::CardView;
use crate::cards;

#[derive(IntoElement)]
pub struct InspectCard {
    pub card: CardView,
    pub width: f32,
}

impl From<&CardView> for InspectCard {
    fn from(card: &CardView) -> Self {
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
    use crate::testing::card_view_for_preview;
    use crate::testing::{self, CardPreviewState, PreviewCard, PreviewElement};

    use super::InspectCard;

    #[test]
    fn inspect_card_ui_png_preview() {
        let config = testing::preview_config(1200, 760);
        let credited = tempfile::tempdir().unwrap();
        let image = cards::FetchedCardImage {
            id: "llanowar-elves-id".to_owned(),
            artist: Some("D. J. Cleland-Hura".to_owned()),
            printed: Some(cards::PrintedCard {
                oracle_text: "{T}: Add {G}.".to_owned(),
                flavor_text: None,
                collector_number: "1".to_owned(),
                set_code: "tst".to_owned(),
                rarity: "common".to_owned(),
                artist: Some("D. J. Cleland-Hura".to_owned()),
                year: 2026,
                set_symbol_svg: None,
            }),
            art_crop: Vec::new(),
        };
        let mut saved = cards::CardImageManifest::default();
        saved.record_fetch("Llanowar Elves", &image, 0);
        saved.save(credited.path());
        let manifest = Arc::new(RwLock::new(cards::CardImageManifest::from(credited.path())));
        let elves_with_artist = PreviewElement {
            label: "credits credited".to_owned(),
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
            label: "credits absent".to_owned(),
            build: Box::new(|cx: &mut App| {
                cx.set_global(cards::CardImageCache::offline());
                InspectCard {
                    card: PreviewCard::new((LLANOWAR_ELVES.definition)()).build(),
                    width: cards::INSPECT_CARD_WIDTH,
                }
                .into_any_element()
            }),
        };
        let gained_and_lost = PreviewElement {
            label: "gained and lost a keyword".to_owned(),
            build: Box::new(|cx: &mut App| {
                use verdigris_rule_engine::BATTLEFIELD;
                use verdigris_rule_engine::mana;
                use verdigris_rule_engine::testing::{
                    ACT_OF_TREASON, GRAVITY_SPHERE, MockGame, P1, P2, WIND_DRAKE,
                };

                use crate::CardView;

                cx.set_global(cards::CardImageCache::offline());
                let (mut game, [p1, p2]) = MockGame::new([
                    P1.battlefield([WIND_DRAKE, GRAVITY_SPHERE])
                        .hand([ACT_OF_TREASON])
                        .mana_pool(mana![R, R, R]),
                    P2,
                ]);
                let drake = game
                    .player(p1)
                    .cards_in(BATTLEFIELD)
                    .exactly::<1>(WIND_DRAKE)
                    .expect("wind drake")[0];
                let treason = game
                    .player(p1)
                    .cards_in(verdigris_rule_engine::HAND)
                    .exactly::<1>(ACT_OF_TREASON)
                    .expect("act of treason")[0];
                let _ = game.play([
                    p1.cast(treason).targeting(drake),
                    p1.pass_priority(),
                    p2.pass_priority(),
                ]);
                let snapshot_card =
                    verdigris_server::CardSnapshot::from_zone(&mut game, p1, BATTLEFIELD, p1)
                        .into_iter()
                        .find(|card| card.name() == "Wind Drake")
                        .expect("wind drake");
                let card = CardView::from(&snapshot_card);
                InspectCard {
                    card,
                    width: cards::INSPECT_CARD_WIDTH,
                }
                .into_any_element()
            }),
        };
        let scene = testing::preview_scene(
            "inspect_card",
            Kind::Component,
            vec![elves_with_artist, elves_without_artist, gained_and_lost],
        );
        scene.run(&config).expect("inspect card PNG previews");
    }

    #[test]
    fn test_usage() {
        let card = card_view_for_preview(CardPreviewState::UntappedGrizzlyBears);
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
