use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use gpui::{App, IntoElement, RenderOnce, Window};

use crate::CardSnapshot;
use crate::layout;
use crate::views;

#[derive(IntoElement)]
pub struct PlayerArea {
    pub player: Entity,
    pub label: String,
    pub life: i32,
    pub library_count: usize,
    pub graveyard_count: usize,
    pub graveyard_top: Option<CardSnapshot>,
    pub battlefield: Vec<CardSnapshot>,
    pub hand: Vec<CardSnapshot>,
    pub is_opponent: bool,
    pub on_card_click: Option<views::CardClickResolver>,
    pub on_hover: Option<views::HoverResolver>,
    pub tile_scale: f32,
}

#[atomic_delegates]
impl RenderOnce for PlayerArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

#[atomic_delegates]
impl PlayerArea {
    pub(crate) fn hidden_hand_strip(&self) -> gpui::AnyElement {}

    pub(crate) fn avatar(&self) -> gpui::AnyElement {}

    pub(crate) fn opponent_seat(&self) -> gpui::AnyElement {}

    pub(crate) fn piles(&self, pile_height: f32) -> gpui::AnyElement {}

    pub(crate) fn rows_available_height(&self, viewport_height: f32) -> f32 {}

    pub(crate) fn local_insets(layout: &layout::BoardLayout) -> (f32, f32) {}

    pub(crate) fn local_avatar_insets(
        &self,
        layout: &layout::BoardLayout,
        viewport_width: f32,
    ) -> (f32, f32) {
    }

    pub(crate) fn battlefield_rows(&self, layout: &layout::BoardLayout) -> Vec<gpui::AnyElement> {}

    pub(crate) fn field_grid_extent(&self, layout: &layout::BoardLayout) -> (usize, usize) {}

    pub(crate) fn shown_field_rows(
        &self,
        layout: &layout::BoardLayout,
    ) -> Vec<Vec<layout::FieldSlot>> {
    }

    pub(crate) fn field_slot(
        &self,
        slot: &layout::FieldSlot,
        tile_width: f32,
        tile_height: f32,
    ) -> gpui::AnyElement {
    }

    pub(crate) fn field_group_tile(
        area: &PlayerArea,
        top: &CardSnapshot,
        count: usize,
        tile_width: f32,
        tile_height: f32,
        face: gpui::AnyElement,
    ) -> gpui::AnyElement {
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;

    use crate::EngineHost;
    use crate::testing;
    use crate::testing::{PlayerAreaPreviewState, PreviewElement};

    use super::PlayerArea;

    #[test]
    fn player_area_ui_png_preview() {
        let config = testing::preview_config(1280, 400);
        let elements = [
            (PlayerAreaPreviewState::OpeningSeat, "opening seat"),
            (
                PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
                "opponent seat with tapped creature",
            ),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |_cx: &mut App| {
                let snapshot = testing::player_snapshot_for_preview(state);
                let area = match state {
                    PlayerAreaPreviewState::OpeningSeat => PlayerArea {
                        player: snapshot.id,
                        label: "Player 1".to_owned(),
                        life: snapshot.life,
                        library_count: snapshot.library.len(),
                        graveyard_count: snapshot.graveyard.len(),
                        graveyard_top: snapshot.graveyard.last().cloned(),
                        battlefield: snapshot.battlefield.clone(),
                        hand: snapshot.hand.clone(),
                        is_opponent: false,
                        on_card_click: None,
                        on_hover: None,
                        tile_scale: 1.0,
                    },
                    PlayerAreaPreviewState::DamagedSeatWithTappedCreature => PlayerArea {
                        player: snapshot.id,
                        label: "Player 2".to_owned(),
                        life: snapshot.life,
                        library_count: snapshot.library.len(),
                        graveyard_count: snapshot.graveyard.len(),
                        graveyard_top: snapshot.graveyard.last().cloned(),
                        battlefield: snapshot.battlefield.clone(),
                        hand: snapshot.hand.clone(),
                        is_opponent: true,
                        on_card_click: None,
                        on_hover: None,
                        tile_scale: 1.0,
                    },
                };
                area.into_any_element()
            }),
        })
        .collect();
        let scene = testing::preview_scene("player_area", Kind::Component, elements);
        scene.run(&config).expect("player area PNG previews");
    }

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let snapshot = host.snapshot().players.first().expect("two players").clone();
        let view = PlayerArea {
            player: Entity::from(player),
            label: "Player 1".to_owned(),
            life: snapshot.life,
            library_count: snapshot.library.len(),
            graveyard_count: snapshot.graveyard.len(),
            graveyard_top: snapshot.graveyard.last().cloned(),
            battlefield: snapshot.battlefield,
            hand: snapshot.hand,
            is_opponent: false,
            on_card_click: None,
            on_hover: None,
            tile_scale: 1.0,
        };
        assert_eq!(view.label, "Player 1");
        assert_eq!(view.life, 20);
        assert_eq!(view.hand.len(), 7);
        assert!(!view.is_opponent);
        assert!(view.graveyard_top.is_none());
    }
}
