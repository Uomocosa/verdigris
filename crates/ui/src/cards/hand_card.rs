use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, App, IntoElement, RenderOnce, Window};
use verdigris_rule_engine::cards::ManaSymbol;

use crate::CardSnapshot;
use crate::CounterSnapshot;
use crate::views;

#[derive(IntoElement)]
pub struct HandCard {
    pub card: CardSnapshot,
    pub mana_symbols: Vec<ManaSymbol>,
    pub width: f32,
    pub(crate) on_click: Option<views::ClickHandler>,
}

#[atomic_delegates]
impl RenderOnce for HandCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[atomic_delegates]
impl HandCard {
    #[must_use]
    pub fn counter_badge(labels: &[CounterSnapshot], width: f32) -> Option<AnyElement> {}
}

#[cfg(test)]
mod tests {
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::cards::{Color, Cost, ManaSymbol, PowerToughness, creature};
    use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS};

    use crate::cards;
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
                    let mana_symbols = card.mana_cost();
                    HandCard {
                        card,
                        mana_symbols,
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
                    let mana_symbols = card.mana_cost();
                    HandCard {
                        card,
                        mana_symbols,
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
                    let mana_symbols = card.mana_cost();
                    HandCard {
                        card,
                        mana_symbols,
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
                        Cost::default().with_phyrexian(Color::Green),
                        PowerToughness {
                            power: 2,
                            toughness: 2,
                        },
                    );
                    let card = PreviewCard::new(definition).build();
                    HandCard {
                        card,
                        mana_symbols: vec![
                            ManaSymbol::Hybrid(Color::White, Color::Blue),
                            ManaSymbol::Phyrexian(Color::Green),
                            ManaSymbol::Hybrid(Color::Black, Color::Red),
                        ],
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
            mana_symbols: card.mana_cost(),
            card,
            width: cards::CARD_REFERENCE_WIDTH,
            on_click: None,
        };
        assert_eq!(view.width, cards::CARD_REFERENCE_WIDTH);
        assert_eq!(
            view.mana_symbols,
            vec![ManaSymbol::Generic(1), ManaSymbol::Green]
        );
    }
}
