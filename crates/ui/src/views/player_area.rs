use atomic_delegate_macros::atomic_delegates;
use gpui::{App, IntoElement, ParentElement, RenderOnce, Window};

use crate::CardView;
use crate::LifeMotion;
use crate::layout;
use crate::views;

#[derive(IntoElement)]
pub struct PlayerArea {
    pub player: u32,
    pub life: i32,
    pub library_count: usize,
    pub graveyard_count: usize,
    pub exile_count: usize,
    pub graveyard_top: Option<CardView>,
    pub battlefield: Vec<CardView>,
    pub hand: Vec<CardView>,
    pub is_opponent: bool,
    pub has_priority: bool,
    pub hidden: Vec<u64>,
    pub life_motion: Option<LifeMotion>,
    pub life_elapsed_ms: u32,
    pub pulse_elapsed_ms: u32,
    pub on_card_click: Option<views::CardClickResolver>,
    pub on_hover: Option<views::HoverResolver>,
    pub on_press: Option<views::PressResolver>,
    pub layout: layout::BoardLayout,
}

#[atomic_delegates]
impl RenderOnce for PlayerArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {}
}

impl PlayerArea {
    pub(crate) fn life_text(&self) -> gpui::AnyElement {
        match &self.life_motion {
            Some(motion) if motion.from != self.life => gpui::div()
                .child(format!(
                    "{}",
                    crate::BoardMotion::life_at(motion, self.life_elapsed_ms)
                ))
                .into_any_element(),
            _ => gpui::div().child(format!("{}", self.life)).into_any_element(),
        }
    }
}

#[atomic_delegates]
impl PlayerArea {
    pub(crate) fn press_down(
        press: Option<views::PressResolver>,
        card: u64,
    ) -> impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) {
    }
    pub(crate) fn press_up(
        press: Option<views::PressResolver>,
        card: u64,
    ) -> impl Fn(&gpui::MouseUpEvent, &mut Window, &mut App) {
    }
    pub(crate) fn hidden_hand_strip(&self, scale_factor: f32) -> gpui::AnyElement {}

    pub(crate) fn avatar_shadows(
        has_priority: bool,
        scale: f32,
        strength: f32,
    ) -> Vec<gpui::BoxShadow> {
    }

    pub(crate) fn life_text_size(life: i32, scale: f32) -> f32 {}

    pub(crate) fn person_outline(scale: f32) -> gpui::AnyElement {}

    pub(crate) fn avatar(&self) -> gpui::AnyElement {}

    pub(crate) fn piles(&self) -> gpui::AnyElement {}

    pub(crate) fn battlefield_rows(
        &self,
        layout: &layout::BoardLayout,
        scale_factor: f32,
    ) -> Vec<gpui::AnyElement> {
    }

    pub(crate) fn shown_field_rows(
        &self,
        layout: &layout::BoardLayout,
    ) -> Vec<(layout::FieldRow, Vec<layout::FieldSlot>)> {
    }

    pub(crate) fn field_slot(
        &self,
        slot: &layout::FieldSlot,
        tile_width: f32,
        tile_height: f32,
        scale_factor: f32,
    ) -> gpui::AnyElement {
    }

    pub(crate) fn field_group_tile(
        area: &PlayerArea,
        top: &CardView,
        count: usize,
        tile_width: f32,
        tile_height: f32,
        faces: Vec<gpui::AnyElement>,
    ) -> gpui::AnyElement {
    }
}

#[cfg(test)]
mod tests {
    use crate::View;
    use gpui::{App, IntoElement as _};
    use lele_preview_core::scene::Kind;

    use crate::EngineHost;
    use crate::LifeMotion;
    use crate::layout;
    use crate::testing;
    use crate::testing::{PlayerAreaPreviewState, PreviewElement};

    use super::PlayerArea;

    #[test]
    fn player_area_ui_png_preview() {
        let config = testing::preview_config(1280, 800);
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
                let snapshot = testing::player_view_for_preview(state);
                let area = match state {
                    PlayerAreaPreviewState::OpeningSeat => PlayerArea {
                        player: snapshot.seat,
                        life: snapshot.life,
                        library_count: snapshot.library.len(),
                        graveyard_count: snapshot.graveyard.len(),
                        exile_count: 0,
                        graveyard_top: snapshot.graveyard.last().cloned(),
                        battlefield: snapshot.battlefield.clone(),
                        hand: snapshot.hand.clone(),
                        is_opponent: false,
                        has_priority: false,
                        hidden: Vec::new(),
                        life_motion: None,
                        life_elapsed_ms: 0,
                        pulse_elapsed_ms: 0,
                        on_card_click: None,
                        on_hover: None,
                        on_press: None,
                        layout: layout::BoardLayout::from_viewport(1280.0, 800.0),
                    },
                    PlayerAreaPreviewState::DamagedSeatWithTappedCreature => PlayerArea {
                        player: snapshot.seat,
                        life: snapshot.life,
                        library_count: snapshot.library.len(),
                        graveyard_count: snapshot.graveyard.len(),
                        exile_count: 0,
                        graveyard_top: snapshot.graveyard.last().cloned(),
                        battlefield: snapshot.battlefield.clone(),
                        hand: snapshot.hand.clone(),
                        is_opponent: true,
                        has_priority: false,
                        hidden: Vec::new(),
                        life_motion: None,
                        life_elapsed_ms: 0,
                        pulse_elapsed_ms: 0,
                        on_card_click: None,
                        on_hover: None,
                        on_press: None,
                        layout: layout::BoardLayout::from_viewport(1280.0, 800.0),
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
    fn player_area_ui_mp4_preview() {
        use lele_gpui_preview::scene::GpuiTimeline;

        let config = testing::preview_config(1280, 800);
        let elements = vec![PreviewElement {
            label: "priority pulse and counting life".to_owned(),
            build: Box::new(move |_cx: &mut App| {
                let snapshot =
                    testing::player_view_for_preview(PlayerAreaPreviewState::OpeningSeat);
                let mut area = testing::player_area_for_preview(&snapshot);
                area.has_priority = true;
                let live_ms = testing::PreviewMotion::live_elapsed_ms();
                area.life_motion = Some(LifeMotion {
                    player: snapshot.seat,
                    from: 17,
                    to: 20,
                    delay_ms: 0,
                });
                area.life = 20;
                area.life_elapsed_ms = live_ms;
                area.pulse_elapsed_ms = live_ms;
                area.into_any_element()
            }),
        }];
        let timeline = GpuiTimeline {
            label: "the avatar breathes".to_owned(),
            frames: 48,
            fps: 30,
            apply: testing::PreviewMotion::apply_live,
        };
        let scene = testing::preview_scene_with_timeline(
            "player_area",
            Kind::Component,
            elements,
            timeline,
        );
        scene.run(&config).expect("player area MP4 preview");
    }

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let snapshot = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new())
            .players
            .into_iter()
            .next()
            .expect("two players");
        let mut view = PlayerArea {
            player: 0,
            life: snapshot.life,
            library_count: snapshot.library.len(),
            graveyard_count: snapshot.graveyard.len(),
            exile_count: 0,
            graveyard_top: snapshot.graveyard.last().cloned(),
            battlefield: snapshot.battlefield,
            hand: snapshot.hand,
            is_opponent: false,
            has_priority: false,
            hidden: Vec::new(),
            life_motion: None,
            life_elapsed_ms: 0,
            pulse_elapsed_ms: 0,
            on_card_click: None,
            on_hover: None,
            on_press: None,
            layout: layout::BoardLayout::from_viewport(1280.0, 800.0),
        };
        view.life_motion = Some(LifeMotion {
            player: view.player,
            from: 17,
            to: 20,
            delay_ms: 0,
        });
        view.life_elapsed_ms = 150;
        let shown = PlayerArea::life_text(&view);
        let _ = shown;
        assert_eq!(view.life, 20);
        assert_eq!(view.hand.len(), 7);
        assert!(!view.is_opponent);
        assert!(view.graveyard_top.is_none());
    }
}
