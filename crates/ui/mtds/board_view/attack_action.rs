use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::turns;

use crate::BoardSnapshot;

pub fn attack_action(board: &BoardSnapshot) -> Option<actions::Action> {
    if board.step != turns::Step::DeclareAttackers
        || board.priority_player != Some(board.active_player)
    {
        return None;
    }
    let active = board.players.iter().find(|player| player.id == board.active_player)?;
    let attackers: Vec<Entity> = active
        .battlefield
        .iter()
        .filter(|card| !card.is_tapped() && card.power_toughness().is_some())
        .map(|card| card.entity)
        .collect();
    if attackers.is_empty() {
        return None;
    }
    Some(actions::Action::DeclareAttackers(attackers))
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::actions;
    use verdigris_rule_engine::turns;

    use crate::{BoardView, EngineHost};

    use super::attack_action;

    #[test]
    fn test_usage() {
        let mut view = BoardView::from(EngineHost::new_two_player());
        let active = view.snapshot.active_player;
        let bears = view
            .snapshot
            .players
            .first()
            .and_then(|player| player.hand.iter().find(|card| card.name() == "Grizzly Bears"))
            .expect("Grizzly Bears")
            .clone();
        view.snapshot.step = turns::Step::DeclareAttackers;
        view.snapshot.priority_player = Some(active);
        view.snapshot.players[0].battlefield.push(bears.clone());

        assert_eq!(
            attack_action(&view.snapshot),
            Some(actions::Action::DeclareAttackers(vec![bears.entity]))
        );
        view.snapshot.step = turns::Step::PrecombatMain;
        assert_eq!(attack_action(&view.snapshot), None);
    }
}
