use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::CardSnapshot;
use crate::views;

#[derive(IntoElement)]
pub struct CardView {
    pub card: CardSnapshot,
    pub(crate) on_click: Option<views::ClickHandler>,
}

#[atomic_delegates]
impl RenderOnce for CardView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use gpui::{App, ClickEvent, IntoElement as _, Window};
    use lele_preview_core::scene::Kind;

    use crate::EngineHost;
    use crate::testing;
    use crate::testing::{CardPreviewState, PreviewElement};
    use crate::views::ClickHandler;

    use super::CardView;

    #[test]
    fn card_view_ui_png_preview() {
        let config = testing::preview_config(960, 540);
        let elements = [
            (CardPreviewState::UntappedForest, "untapped Forest land"),
            (
                CardPreviewState::TappedGrizzlyBears,
                "tapped Grizzly Bears creature",
            ),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |_cx: &mut App| {
                let click_handler = || -> Option<ClickHandler> {
                    Some(Box::new(|_: &ClickEvent, _: &mut Window, _: &mut App| {}))
                };
                let view = match state {
                    CardPreviewState::UntappedForest => CardView {
                        card: testing::card_snapshot_for_preview(CardPreviewState::UntappedForest),
                        on_click: click_handler(),
                    },
                    CardPreviewState::TappedGrizzlyBears => CardView {
                        card: testing::card_snapshot_for_preview(
                            CardPreviewState::TappedGrizzlyBears,
                        ),
                        on_click: click_handler(),
                    },
                };
                view.into_any_element()
            }),
        })
        .collect();
        let scene = testing::preview_scene("card_view", Kind::Component, elements);
        scene.run(&config).expect("card view PNG previews");
    }

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let card = host
            .snapshot()
            .players
            .first()
            .expect("two players")
            .hand
            .first()
            .expect("seven cards")
            .clone();
        let view = CardView {
            card,
            on_click: None,
        };
        assert_eq!(view.card.name, "Forest");
        assert!(view.card.is_land);
    }
}
