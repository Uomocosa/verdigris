use std::path::Path;

use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, App, IntoElement, RenderOnce, Window};

use crate::CardSnapshot;
use crate::views;

#[derive(IntoElement)]
pub struct CardView {
    pub card: CardSnapshot,
    pub face: views::CardFace,
    pub(crate) on_click: Option<views::ClickHandler>,
}

#[atomic_delegates]
impl RenderOnce for CardView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[atomic_delegates]
impl CardView {
    pub(crate) fn full_tile(&self, image: Option<&Path>, corner_radius: f32) -> AnyElement {}
    pub(crate) fn field_tile(
        &self,
        image: Option<&Path>,
        corner_radius: f32,
        tile_height: f32,
    ) -> AnyElement {
    }
    pub(crate) fn actionable_shadows(&self) -> Vec<gpui::BoxShadow> {}
}

#[cfg(test)]
mod tests {
    use gpui::{App, ClickEvent, IntoElement as _, Window};
    use lele_gpui_preview::scene::GpuiTimeline;
    use lele_preview_core::scene::Kind;

    use crate::EngineHost;
    use crate::testing;
    use crate::testing::{CardPreviewState, PreviewElement};
    use crate::views::{CardFace, ClickHandler, FIELD_TILE_HEIGHT};

    use super::CardView;

    #[test]
    fn card_view_ui_png_preview() {
        let config = testing::preview_config(960, 540);
        let cases = [
            (
                CardPreviewState::UntappedForest,
                CardFace::Full,
                "Forest full",
            ),
            (
                CardPreviewState::UntappedGrizzlyBears,
                CardFace::Full,
                "Grizzly Bears full",
            ),
            (
                CardPreviewState::UntappedForest,
                CardFace::Field(FIELD_TILE_HEIGHT),
                "Forest field",
            ),
            (
                CardPreviewState::UntappedGrizzlyBears,
                CardFace::Field(FIELD_TILE_HEIGHT),
                "Grizzly Bears field",
            ),
            (
                CardPreviewState::TappedGrizzlyBears,
                CardFace::Field(FIELD_TILE_HEIGHT),
                "Grizzly Bears field tapped",
            ),
            (
                CardPreviewState::UntappedForest,
                CardFace::Back,
                "card back",
            ),
        ];
        let elements = cases
            .into_iter()
            .map(|(state, face, label)| PreviewElement {
                label: label.to_owned(),
                build: Box::new(move |_cx: &mut App| {
                    let card = testing::card_snapshot_for_preview(state);
                    let view = match face {
                        CardFace::Back => CardView {
                            card,
                            face,
                            on_click: Option::<ClickHandler>::None,
                        },
                        CardFace::Full
                        | CardFace::Field(_)
                        | CardFace::Pile(_)
                        | CardFace::Inspect => CardView {
                            card,
                            face,
                            on_click: Some(std::rc::Rc::new(
                                |_: &ClickEvent, _: &mut Window, _: &mut App| {},
                            )),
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
    fn card_view_ui_mp4_preview() {
        let mut config = testing::preview_config(960, 540);
        config.lead_in_frames = 2;
        let elements = vec![PreviewElement {
            label: "untapped to tapped".to_owned(),
            build: Box::new(|_cx: &mut App| {
                testing::animated_card_view_for_preview().into_any_element()
            }),
        }];
        let timeline = GpuiTimeline {
            label: "untapped to tapped".to_owned(),
            frames: 18,
            fps: 30,
            apply: testing::PreviewCardTap::apply,
        };
        let scene = testing::preview_scene_with_timeline(
            "card_view_tap",
            Kind::Component,
            elements,
            timeline,
        );
        scene.run(&config).expect("card view tap MP4 preview");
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
            face: CardFace::Full,
            on_click: None,
        };
        assert_eq!(view.card.name(), "Forest");
        assert!(view.card.is_land());
    }
}
