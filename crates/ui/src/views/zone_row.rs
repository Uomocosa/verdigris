use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use gpui::{App, IntoElement, RenderOnce, Window};
use verdigris_rule_engine::zones;

use crate::CardSnapshot;
use crate::views;

#[derive(IntoElement)]
pub struct ZoneRow {
    pub label: String,
    pub cards: Vec<CardSnapshot>,
    pub face: views::CardFace,
    pub player: Entity,
    pub zone: zones::Zone,
    pub on_card_click: Option<views::CardClickResolver>,
}

#[atomic_delegates]
impl RenderOnce for ZoneRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;
    use verdigris_rule_engine::zones;

    use crate::EngineHost;
    use crate::testing;
    use crate::testing::{PreviewElement, ZoneRowPreviewState};
    use crate::views::CardFace;

    use super::ZoneRow;

    #[test]
    fn zone_row_ui_png_preview() {
        let config = testing::preview_config(960, 540);
        let elements = [
            (
                ZoneRowPreviewState::EmptyBattlefield,
                "empty battlefield row",
            ),
            (ZoneRowPreviewState::PopulatedHand, "populated hand row"),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |_cx: &mut App| {
                let snapshot = testing::player_snapshot_for_preview(
                    testing::PlayerAreaPreviewState::OpeningSeat,
                );
                let row = match state {
                    ZoneRowPreviewState::EmptyBattlefield => ZoneRow {
                        label: "Battlefield".to_owned(),
                        cards: Vec::new(),
                        face: CardFace::Field,
                        player: Entity::PLACEHOLDER,
                        zone: zones::Zone::Battlefield,
                        on_card_click: None,
                    },
                    ZoneRowPreviewState::PopulatedHand => ZoneRow {
                        label: "Hand".to_owned(),
                        cards: snapshot.hand,
                        face: CardFace::Full,
                        player: Entity::PLACEHOLDER,
                        zone: zones::Zone::Hand,
                        on_card_click: None,
                    },
                };
                row.into_any_element()
            }),
        })
        .collect();
        let scene = testing::preview_scene("zone_row", Kind::Component, elements);
        scene.run(&config).expect("zone row PNG previews");
    }

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let cards = host.snapshot().players.first().expect("two players").hand.clone();
        let row = ZoneRow {
            label: "Hand".to_owned(),
            cards,
            face: CardFace::Full,
            player: Entity::from(player),
            zone: zones::Zone::Hand,
            on_card_click: None,
        };
        assert_eq!(row.label, "Hand");
        assert_eq!(row.cards.len(), 7);
    }
}
