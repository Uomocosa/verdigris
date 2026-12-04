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
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;
    use verdigris_rule_engine::testing::FOREST;

    use crate::cards;
    use crate::testing::card_snapshot_for_preview;
    use crate::testing::{self, CardPreviewState, PreviewCard, PreviewElement};

    use super::InspectCard;

    #[test]
    fn inspect_card_ui_png_preview() {
        let config = testing::preview_config(1200, 760);
        let bears = PreviewElement {
            label: "Grizzly Bears".to_owned(),
            build: Box::new(|_cx: &mut App| {
                InspectCard {
                    card: card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears),
                    width: cards::INSPECT_CARD_WIDTH,
                }
                .into_any_element()
            }),
        };
        let forest = PreviewElement {
            label: "Forest".to_owned(),
            build: Box::new(|_cx: &mut App| {
                let card = PreviewCard::new((FOREST.definition)()).build();
                InspectCard {
                    card,
                    width: cards::INSPECT_CARD_WIDTH,
                }
                .into_any_element()
            }),
        };
        let scene = testing::preview_scene("inspect_card", Kind::Component, vec![bears, forest]);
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
