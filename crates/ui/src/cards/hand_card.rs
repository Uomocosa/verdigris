use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, RenderOnce, Window};
use mirrorworks::Shape;

use crate::CardSnapshot;
use crate::views;

#[derive(IntoElement)]
pub struct HandCard {
    pub card: CardSnapshot,
    pub width: f32,
    pub(crate) on_click: Option<views::ClickHandler>,
}

#[atomic_delegates]
impl RenderOnce for HandCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

impl HandCard {
    #[must_use]
    pub fn height_for(width: f32) -> f32 {
        let (units_w, units_h) = Shape::Full.units();
        width * units_h / units_w
    }
}

#[rustfmt::skip]
impl HandCard {
    #[must_use]
    pub fn corner_radius(width: f32) -> f32 {
        width * 36.0 / 744.0
    }
}

#[cfg(test)]
mod tests {
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::cards::{Color, Mana, PowerToughness, creature};
    use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS};

    use crate::testing::{self, PreviewCard, PreviewElement};

    use super::HandCard;

    #[test]
    fn hand_card_ui_png_preview() {
        let config = testing::preview_config(1200, 760);
        for (scene_name, width) in [("hand_card", 190.0), ("hand_card_large", 380.0)] {
            let bears = PreviewElement {
                label: "Grizzly Bears".to_owned(),
                build: Box::new(move |_cx: &mut App| {
                    let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
                    HandCard {
                        card,
                        width,
                        on_click: None,
                    }
                    .into_any_element()
                }),
            };
            let forest = PreviewElement {
                label: "Forest".to_owned(),
                build: Box::new(move |_cx: &mut App| {
                    let card = PreviewCard::new((FOREST.definition)()).build();
                    HandCard {
                        card,
                        width,
                        on_click: None,
                    }
                    .into_any_element()
                }),
            };
            let buffed = PreviewElement {
                label: "Grizzly Bears buffed".to_owned(),
                build: Box::new(move |_cx: &mut App| {
                    let card = PreviewCard::new((GRIZZLY_BEARS.definition)())
                        .with_counter(PLUS_ONE_PLUS_ONE, 2)
                        .with_current_power_toughness(4, 4)
                        .build();
                    HandCard {
                        card,
                        width,
                        on_click: None,
                    }
                    .into_any_element()
                }),
            };
            let symbols = PreviewElement {
                label: "Symbol Test".to_owned(),
                build: Box::new(move |_cx: &mut App| {
                    let definition = creature(
                        "Symbol Test",
                        Mana::default().with_phyrexian(Color::Green),
                        PowerToughness {
                            power: 2,
                            toughness: 2,
                        },
                    );
                    let card = PreviewCard::new(definition).build();
                    HandCard {
                        card,
                        width,
                        on_click: None,
                    }
                    .into_any_element()
                }),
            };
            let scene = testing::preview_scene(
                scene_name,
                Kind::Component,
                vec![bears, forest, buffed, symbols],
            );
            scene.run(&config).expect("hand card PNG previews");
        }
    }

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)()).build();
        let view = HandCard {
            card,
            width: 190.0,
            on_click: None,
        };
        assert_eq!(view.width, 190.0);
        assert!((HandCard::height_for(744.0) - 1040.0).abs() < 0.01);
    }
}
