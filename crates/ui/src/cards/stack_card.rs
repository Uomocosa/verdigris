use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::CardView;

#[derive(IntoElement)]
pub struct StackCard {
    pub card: CardView,
    pub width: f32,
}

#[atomic_delegates]
impl RenderOnce for StackCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;
    use verdigris_rule_engine::testing::FOREST;

    use crate::cards;
    use crate::testing::card_view_for_preview;
    use crate::testing::{self, CardPreviewState, PreviewCard, PreviewElement};

    use super::StackCard;

    #[test]
    fn stack_card_ui_png_preview() {
        let config = testing::preview_config(1200, 760);
        let bears = PreviewElement {
            label: "Grizzly Bears".to_owned(),
            build: Box::new(|_cx: &mut App| {
                StackCard {
                    card: card_view_for_preview(CardPreviewState::UntappedGrizzlyBears),
                    width: cards::STACK_CARD_WIDTH,
                }
                .into_any_element()
            }),
        };
        let forest = PreviewElement {
            label: "Forest".to_owned(),
            build: Box::new(|_cx: &mut App| {
                let card = PreviewCard::new((FOREST.definition)()).build();
                StackCard {
                    card,
                    width: cards::STACK_CARD_WIDTH,
                }
                .into_any_element()
            }),
        };
        let bolt = PreviewElement {
            label: "Lightning Bolt on the stack".to_owned(),
            build: Box::new(|cx: &mut App| {
                use verdigris_rule_engine::STACK;
                use verdigris_rule_engine::testing::{
                    GRIZZLY_BEARS as BOLT_TARGET, LIGHTNING_BOLT, MockGame, P1, P2,
                };

                use crate::CardView;

                cx.set_global(cards::CardImageCache::offline());
                let (mut game, [p1, p2]) = MockGame::new([
                    P1.battlefield([BOLT_TARGET])
                        .hand([LIGHTNING_BOLT])
                        .mana_pool(verdigris_rule_engine::mana![R]),
                    P2,
                ]);
                let [bears] = game
                    .player(p1)
                    .cards_in(verdigris_rule_engine::BATTLEFIELD)
                    .exactly::<1>(BOLT_TARGET)
                    .expect("target bears");
                let [bolt] = game
                    .player(p1)
                    .cards_in(verdigris_rule_engine::HAND)
                    .exactly::<1>(LIGHTNING_BOLT)
                    .expect("bolt in hand");
                let _ = p2;
                let _ = game.play([p1.cast(bolt).targeting(bears)]);
                let snapshot_card =
                    verdigris_server::CardSnapshot::from_zone(&mut game, p1, STACK, p1)
                        .into_iter()
                        .find(|card| card.name() == "Lightning Bolt")
                        .expect("bolt on the stack");
                let card = CardView::from(&snapshot_card);
                StackCard {
                    card,
                    width: cards::STACK_CARD_WIDTH,
                }
                .into_any_element()
            }),
        };
        let scene =
            testing::preview_scene("stack_card", Kind::Component, vec![bears, forest, bolt]);
        scene.run(&config).expect("stack card PNG previews");
    }

    #[test]
    fn test_usage() {
        let card = card_view_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let view = StackCard {
            card,
            width: cards::STACK_CARD_WIDTH,
        };
        assert_eq!(view.card.name(), "Grizzly Bears");
        assert_eq!(view.width, cards::STACK_CARD_WIDTH);
    }
}
