use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use gpui::{Context, IntoElement, Render, Window};
use verdigris_rule_engine::actions;
use verdigris_rule_engine::testing;

use crate::views;
use crate::{BoardSnapshot, EngineHost, PlayerSnapshot};

pub struct BoardView {
    pub engine: EngineHost,
    pub snapshot: BoardSnapshot,
}

impl From<EngineHost> for BoardView {
    fn from(mut engine: EngineHost) -> Self {
        let snapshot = engine.snapshot();
        Self { engine, snapshot }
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
}

#[atomic_delegates]
impl BoardView {
    pub(crate) fn label_for(board: &BoardSnapshot, entity: Entity) -> String {}
    pub(crate) fn player_area(board: &BoardSnapshot, player: &PlayerSnapshot) -> views::PlayerArea {
    }
}

#[cfg(test)]
mod tests {
    use crate::{BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        assert_eq!(view.snapshot.turn_number, 1);
        assert_eq!(view.snapshot.players.len(), 2);
        assert!(view.snapshot.players.iter().all(|player| player.life == 20));
    }
}
