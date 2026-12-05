use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, App, IntoElement, RenderOnce, Window};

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
    pub(crate) fn live_tile(
        card: &CardSnapshot,
        width: f32,
        height: f32,
        cache: &cards::CardImageCache,
    ) -> AnyElement {
    }
}

#[cfg(test)]
impl BattlefieldCard {
    fn stack_preview_element(width: f32, height: f32) -> gpui::AnyElement {
        use gpui::{IntoElement as _, ParentElement, Styled, div, px, rgb};
        use verdigris_rule_engine::testing::FOREST;

        use crate::cards;
        use crate::testing::{self, PreviewCard};
        use crate::views;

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
                    .rounded(px(width * cards::FIELD_FRAME_CORNER_RATIO))
                    .border(px(cards::FIELD_RIM_PX))
                    .border_color(rgb(cards::GREEN_TINT))
                    .bg(rgb(cards::FRAME_FILL))
            }))
            .child(
                div()
                    .absolute()
                    .left(px(2.0 * shift))
                    .top(px(2.0 * shift))
                    .child(testing::battlefield_card_for_preview(&card, width, height)),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(2.0))
                    .right(px(2.0))
                    .rounded(px(4.0))
                    .bg(rgb(0x003a_3a4a))
                    .px(px(4.0))
                    .child("x3"),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{App, IntoElement as _, ParentElement, Styled, div, px};
    use lele_gpui_preview::scene::GpuiTimeline;
    use lele_preview_core::scene::Kind;
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS};

    use super::BattlefieldCard;
    use crate::cards;
    use crate::layout;
    use crate::testing;
    use crate::testing::{
        CardPreviewState, PreviewCard, PreviewCardTap, PreviewElement, card_snapshot_for_preview,
    };

    #[test]
    fn battlefield_card_ui_png_preview() {
        let config = testing::preview_config(1200, 760);
        let width = layout::PREFERRED_FIELD_TILE_WIDTH;
        let height = layout::PREFERRED_FIELD_TILE_HEIGHT;
        let bears = card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let buffed = PreviewCard::new((GRIZZLY_BEARS.definition)())
            .with_counter(PLUS_ONE_PLUS_ONE, 2)
            .with_current_power_toughness(4, 4)
            .build();
        let live = [
            ("Grizzly Bears", bears.clone()),
            ("Grizzly Bears buffed with counter", buffed.clone()),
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
                    BattlefieldCard {
                        card: card.clone(),
                        width,
                        height,
                        on_click: None,
                    }
                    .into_any_element()
                }),
            })
            .collect();
        let comparisons = [
            ("Grizzly Bears · live | drawn 0°", bears.clone(), 0.0),
            ("Grizzly Bears buffed · live | drawn 0°", buffed, 0.0),
            (
                "Forest · live | drawn 0°",
                PreviewCard::new((FOREST.definition)()).build(),
                0.0,
            ),
            ("Grizzly Bears · drawn 40°", bears, 40.0),
        ];
        for (label, card, degrees) in comparisons {
            elements.push(PreviewElement {
                label: label.to_owned(),
                build: Box::new(move |_cx: &mut App| {
                    let drawn = cards::FieldTilePicture {
                        face: cards::FieldTileFace::from(&card),
                        degrees,
                        width,
                        height,
                    };
                    if degrees == 0.0 {
                        div()
                            .flex()
                            .gap(px(10.0))
                            .child(BattlefieldCard {
                                card: card.clone(),
                                width,
                                height,
                                on_click: None,
                            })
                            .child(drawn)
                            .into_any_element()
                    } else {
                        drawn.into_any_element()
                    }
                }),
            });
        }
        elements.push(PreviewElement {
            label: "Forest x3 stack".to_owned(),
            build: Box::new(move |_cx: &mut App| {
                BattlefieldCard::stack_preview_element(width, height)
            }),
        });
        let scene = testing::preview_scene("battlefield_card", Kind::Component, elements);
        scene.run(&config).expect("battlefield card PNG previews");
    }

    #[test]
    fn battlefield_card_ui_mp4_preview() {
        let mut config = testing::preview_config(960, 540);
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
        let view = BattlefieldCard {
            card,
            width: layout::PREFERRED_FIELD_TILE_WIDTH,
            height: layout::PREFERRED_FIELD_TILE_HEIGHT,
            on_click: None,
        };
        assert_eq!(view.card.name(), "Grizzly Bears");
        assert_eq!(view.width, layout::PREFERRED_FIELD_TILE_WIDTH);
    }
}
