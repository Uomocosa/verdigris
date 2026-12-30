use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};
use mirrorworks::Shape;

use crate::CardSnapshot;
use crate::cards;
use crate::views;

#[derive(IntoElement)]
pub struct BattlefieldCard {
    pub card: CardSnapshot,
    pub width: f32,
    pub height: f32,
    pub(crate) on_click: Option<views::ClickHandler>,
}

#[atomic_delegates]
impl RenderOnce for BattlefieldCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[atomic_delegates]
impl BattlefieldCard {
    #[must_use]
    pub fn visual(
        card: &CardSnapshot,
        width: f32,
        height: f32,
        picture_width: f32,
        degrees: f32,
        cache: &cards::CardImageCache,
        scale_factor: f32,
    ) -> gpui::AnyElement {
    }
    #[must_use]
    pub fn face_visual(
        card: &CardSnapshot,
        width: f32,
        height: f32,
        picture_width: f32,
        degrees: f32,
        cache: &cards::CardImageCache,
        scale_factor: f32,
    ) -> gpui::AnyElement {
    }
    #[must_use]
    pub fn shadow_visual(
        card: &CardSnapshot,
        width: f32,
        height: f32,
        picture_width: f32,
        degrees: f32,
        cache: &cards::CardImageCache,
        scale_factor: f32,
    ) -> gpui::AnyElement {
    }
}

impl BattlefieldCard {
    #[must_use]
    pub fn height_for(width: f32) -> f32 {
        let (units_w, units_h) = Shape::Battlefield.units();
        width * units_h / units_w
    }
}

#[rustfmt::skip]
impl BattlefieldCard {
    #[must_use]
    pub fn corner_radius(width: f32) -> f32 {
        width * 7.0 / 140.0
    }
}

#[cfg(test)]
mod tests {
    use gpui::{App, IntoElement as _, ParentElement as _, Styled as _, div, px, rgb, rgba};
    use lele_gpui_preview::scene::GpuiTimeline;
    use lele_preview_core::scene::Kind;
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS};

    use super::BattlefieldCard;
    use crate::layout;
    use crate::testing;
    use crate::testing::{
        CardPreviewState, PreviewCard, PreviewCardTap, PreviewElement, card_snapshot_for_preview,
    };
    use crate::views;

    #[test]
    fn battlefield_card_ui_png_preview() {
        let config = testing::preview_config(1200, 760);
        let width = layout::FIELD_CARD_WIDTH;
        let height = BattlefieldCard::height_for(width);
        let bears = card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let buffed = PreviewCard::new((GRIZZLY_BEARS.definition)())
            .with_counter(PLUS_ONE_PLUS_ONE, 2)
            .with_current_power_toughness(4, 4)
            .build();
        let live = [
            ("Grizzly Bears", bears),
            ("Grizzly Bears buffed with counter", buffed),
            (
                "tapped Grizzly Bears",
                card_snapshot_for_preview(CardPreviewState::TappedGrizzlyBears),
            ),
            (
                "tapped Grizzly Bears buffed with counter",
                PreviewCard::new((GRIZZLY_BEARS.definition)())
                    .with_counter(PLUS_ONE_PLUS_ONE, 2)
                    .with_current_power_toughness(4, 4)
                    .tapped()
                    .build(),
            ),
            (
                "tapped Forest",
                PreviewCard::new((FOREST.definition)()).tapped().build(),
            ),
            ("Forest", PreviewCard::new((FOREST.definition)()).build()),
            (
                "can attack (cyan glow)",
                PreviewCard::new((GRIZZLY_BEARS.definition)()).playable().build(),
            ),
        ];
        let mut elements: Vec<PreviewElement> = live
            .into_iter()
            .map(|(label, card)| PreviewElement {
                label: label.to_owned(),
                build: Box::new(move |_cx: &mut App| {
                    testing::battlefield_card_for_preview(&card, width, height).into_any_element()
                }),
            })
            .collect();
        elements.push(PreviewElement {
            label: "Forest x3 stack".to_owned(),
            build: Box::new(move |_cx: &mut App| {
                let card = PreviewCard::new((FOREST.definition)()).build();
                let shift = 5.0;
                div()
                    .relative()
                    .w(px(2.0_f32.mul_add(shift, width)))
                    .h(px(2.0_f32.mul_add(shift, height)))
                    .children((0..2).map(|index| {
                        let offset = shift * views::HandFan::scalar_count(index);
                        div()
                            .absolute()
                            .left(px(offset))
                            .top(px(offset))
                            .w(px(width))
                            .h(px(height))
                            .rounded(px(BattlefieldCard::corner_radius(width)))
                            .bg(rgb(views::BADGE_BACKGROUND))
                    }))
                    .child(
                        div().absolute().left(px(2.0 * shift)).top(px(2.0 * shift)).child(
                            BattlefieldCard {
                                card,
                                width,
                                height,
                                on_click: None,
                            },
                        ),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom(px(2.0))
                            .right(px(2.0))
                            .rounded(px(4.0))
                            .bg(rgba(views::BADGE_BACKGROUND))
                            .px(px(4.0))
                            .child("x3"),
                    )
                    .into_any_element()
            }),
        });
        let scene = testing::preview_scene("battlefield_card", Kind::Component, elements);
        scene.run(&config).expect("battlefield card PNG previews");
    }

    #[test]
    fn battlefield_card_ui_mp4_preview() {
        let mut config = testing::preview_config(800, 600);
        config.lead_in_frames = 2;
        let elements = vec![PreviewElement {
            label: "untapped to tapped".to_owned(),
            build: Box::new(|_cx: &mut App| {
                testing::animated_battlefield_card_for_preview().into_any_element()
            }),
        }];
        let timeline = GpuiTimeline {
            label: "untapped to tapped".to_owned(),
            frames: 24,
            fps: 30,
            apply: PreviewCardTap::apply,
        };
        let scene = testing::preview_scene_with_timeline(
            "battlefield_card_tap",
            Kind::Component,
            elements,
            timeline,
        );
        scene.run(&config).expect("battlefield card tap MP4 preview");
    }

    #[test]
    fn test_usage() {
        let card = card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let width = layout::FIELD_CARD_WIDTH;
        let height = BattlefieldCard::height_for(width);
        let view = BattlefieldCard {
            card,
            width,
            height,
            on_click: None,
        };
        assert_eq!(view.card.name(), "Grizzly Bears");
        assert_eq!(view.width, layout::FIELD_CARD_WIDTH);
        assert!((view.height - layout::PREFERRED_FIELD_TILE_HEIGHT).abs() < 0.01);
    }
}
