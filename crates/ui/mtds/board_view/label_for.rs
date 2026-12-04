use bevy::prelude::Entity;

use crate::BoardSnapshot;

pub fn label_for(board: &BoardSnapshot, entity: Entity) -> String {
    board.players.iter().position(|player| player.id == entity).map_or_else(
        || "unknown".to_owned(),
        |index| format!("Player {}", index.saturating_add(1)),
    )
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::{BoardView, EngineHost};

    use super::label_for;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        let active = view.snapshot.active_player;
        assert_eq!(label_for(&view.snapshot, active), "Player 1");
        assert_eq!(label_for(&view.snapshot, Entity::PLACEHOLDER), "unknown");
    }
}
