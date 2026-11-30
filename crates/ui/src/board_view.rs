use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use gpui::{Context, IntoElement, Render, Window};
use verdigris_rule_engine::actions;
use verdigris_rule_engine::testing;

use crate::views::{self, CardClickResolver, CardClickTarget};
use crate::{BoardSnapshot, EngineHost, PlayerSnapshot};

pub struct BoardView {
    pub engine: EngineHost,
    pub snapshot: BoardSnapshot,
    pub toast: Option<String>,
}

impl From<EngineHost> for BoardView {
    fn from(mut engine: EngineHost) -> Self {
        let snapshot = engine.snapshot();
        Self {
            engine,
            snapshot,
            toast: None,
        }
    }
}

#[atomic_delegates]
impl Render for BoardView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {}
}

impl BoardView {
    #[must_use]
    pub fn submit(
        &mut self,
        player: testing::TestPlayer,
        action: actions::Action,
    ) -> Option<actions::Rejected> {
        let rejected = self.engine.submit(player, action);
        self.snapshot = self.engine.snapshot();
        rejected
    }

    pub fn apply(
        &mut self,
        player: testing::TestPlayer,
        action: actions::Action,
        cx: &mut Context<Self>,
    ) {
        let rejected = self.engine.submit(player, action);
        self.refresh(rejected, cx);
    }

    pub fn click_card(&mut self, target: &CardClickTarget, cx: &mut Context<Self>) {
        let Some((player, action)) =
            self.engine.action_for_click(target.player, &target.card, target.zone)
        else {
            return;
        };
        self.apply(player, action, cx);
    }

    pub fn pass_priority(&mut self, cx: &mut Context<Self>) {
        let Some(player) = self.engine.acting_player() else {
            return;
        };
        self.apply(player, actions::Action::PassPriority, cx);
    }

    pub fn next_step(&mut self, cx: &mut Context<Self>) {
        let rejected = self.engine.pass_all();
        self.refresh(rejected, cx);
    }

    pub fn attack_all(&mut self, cx: &mut Context<Self>) {
        let Some(player) = self.engine.acting_player() else {
            return;
        };
        let Some(action) = Self::attack_action(&self.snapshot) else {
            return;
        };
        self.apply(player, action, cx);
    }

    pub fn new_game(&mut self, cx: &mut Context<Self>) {
        self.engine = EngineHost::new_two_player();
        self.refresh(None, cx);
    }
}

#[atomic_delegates]
impl BoardView {
    pub(crate) fn refresh(&mut self, rejected: Option<actions::Rejected>, cx: &mut Context<Self>) {}
    pub(crate) fn attack_action(board: &BoardSnapshot) -> Option<actions::Action> {}
    pub(crate) fn choice_label(board: &BoardSnapshot) -> Option<String> {}
    pub(crate) fn label_for(board: &BoardSnapshot, entity: Entity) -> String {}
    pub(crate) fn player_area(
        board: &BoardSnapshot,
        player: &PlayerSnapshot,
        on_card_click: CardClickResolver,
        is_opponent: bool,
    ) -> views::PlayerArea {
    }
    pub(crate) fn phase_bar(
        board: &BoardSnapshot,
        toast: Option<String>,
        action_bar: views::ActionBar,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn win_overlay(board: &BoardSnapshot) -> Option<gpui::AnyElement> {}
}

#[cfg(test)]
mod tests {
    use gpui::{App, AppContext as _, IntoElement as _};
    use lele_preview_core::scene::Kind;

    use crate::testing;
    use crate::testing::{PreviewBoardState, PreviewElement};
    use crate::{BoardView, EngineHost};

    #[test]
    fn board_view_ui_png_preview() {
        let config = testing::preview_config(1280, 800);
        let elements = [
            (PreviewBoardState::Opening, "opening board"),
            (PreviewBoardState::CanAttack, "attack available"),
            (PreviewBoardState::PendingDiscard, "pending discard"),
            (PreviewBoardState::GameOver, "game over"),
            (PreviewBoardState::GroupedLands, "grouped lands"),
            (PreviewBoardState::OpponentPermanents, "opponent permanents"),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |cx: &mut App| {
                let view: gpui::AnyView = cx.new(|_| testing::board_view_for_preview(state)).into();
                view.into_any_element()
            }),
        })
        .collect();
        let scene = testing::preview_scene("board_view", Kind::App, elements);
        scene.run(&config).expect("board view PNG previews");
    }

    #[test]
    fn board_view_portrait_png_preview() {
        let config = testing::preview_config(800, 1280);
        let elements = [
            (PreviewBoardState::Opening, "opening board"),
            (PreviewBoardState::CanAttack, "attack available"),
            (PreviewBoardState::PendingDiscard, "pending discard"),
            (PreviewBoardState::GameOver, "game over"),
            (PreviewBoardState::GroupedLands, "grouped lands"),
            (PreviewBoardState::OpponentPermanents, "opponent permanents"),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |cx: &mut App| {
                let view: gpui::AnyView = cx.new(|_| testing::board_view_for_preview(state)).into();
                view.into_any_element()
            }),
        })
        .collect();
        let scene = testing::preview_scene("board_view_portrait", Kind::App, elements);
        scene.run(&config).expect("board view PNG previews");
    }

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        assert_eq!(view.snapshot.turn_number, 1);
        assert_eq!(view.snapshot.players.len(), 2);
        assert!(view.snapshot.players.iter().all(|player| player.life == 20));
        assert_eq!(view.toast, None);
    }
}
