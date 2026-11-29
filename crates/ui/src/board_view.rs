use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px, rgb};
use verdigris_rule_engine::actions;
use verdigris_rule_engine::testing;

use crate::{BoardSnapshot, EngineHost};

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

impl Render for BoardView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let board = &self.snapshot;
        div()
            .flex()
            .flex_col()
            .size_full()
            .gap(px(12.0))
            .p(px(24.0))
            .bg(rgb(0x001e_1e1e))
            .text_color(rgb(0x00e0_e0e0))
            .child(div().text_2xl().child(format!("Turn {} — {:?}", board.turn_number, board.step)))
            .child(format!(
                "Active player: {}",
                Self::label_for(board, board.active_player)
            ))
            .child(format!(
                "Priority: {}",
                board.priority_player.map_or_else(
                    || "none".to_owned(),
                    |entity| Self::label_for(board, entity)
                )
            ))
            .child(div().flex().flex_row().gap(px(24.0)).children(
                board.players.iter().enumerate().map(|(index, player)| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(format!(
                            "Player {} — life {}",
                            index.saturating_add(1),
                            player.life
                        ))
                        .child(format!("Hand: {}", player.hand.len()))
                        .child(format!("Library: {}", player.library.len()))
                        .child(format!("Battlefield: {}", player.battlefield.len()))
                }),
            ))
    }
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
