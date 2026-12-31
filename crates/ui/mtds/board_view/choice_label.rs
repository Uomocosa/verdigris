use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::events;

use crate::BoardSnapshot;

pub fn choice_label(board: &BoardSnapshot) -> Option<String> {
    let choice = board.pending_choice.as_ref()?;
    let chooser: Entity = *choice.player();
    let seat = board.players.iter().position(|player| player.id == chooser)?;
    let label = format!("Player {}", seat.saturating_add(1));
    match choice {
        actions::Choice::Pick(pick) if pick.id == events::discard::CHOOSE_DISCARDS => {
            let count = pick.count.max;
            let noun = if count == 1 { "card" } else { "cards" };
            Some(format!("{label}: discard {count} {noun}"))
        }
        actions::Choice::Pick(pick) => {
            Some(format!("{label}: choose {} ({})", pick.count.max, *pick.id))
        }
        actions::Choice::CombatDamage(_) => Some(format!("{label}: assign combat damage")),
        actions::Choice::Replacement(_) => Some(format!("{label}: choose replacement")),
        actions::Choice::Modes(_) => Some(format!("{label}: choose a mode")),
        actions::Choice::Number(choice) => Some(format!(
            "{label}: announce a number up to {}",
            choice.maximum
        )),
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};

    use crate::{BoardView, EngineHost};

    use super::choice_label;

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        assert_eq!(choice_label(&view.snapshot), None);

        let (mut game, players) = MockGame::new([P1.hand([GRIZZLY_BEARS; 8]), P2]);
        let [first, second] = players;
        game.play([first.end_turn(), second.end_turn()]).expect("turn ends");
        let mut host = EngineHost { game, players };
        assert_eq!(
            choice_label(&host.snapshot(0)),
            Some("Player 1: discard 1 card".to_owned())
        );
    }
}
