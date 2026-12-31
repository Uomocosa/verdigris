use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::turns;

use crate::View;

pub fn attack_action(board: &View) -> Option<actions::Action> {
    if board.step != turns::Step::DeclareAttackers || board.priority_seat != Some(board.active_seat)
    {
        return None;
    }
    let active = board.players.iter().find(|player| player.seat == board.active_seat)?;
    let attackers: Vec<Entity> = active
        .battlefield
        .iter()
        .filter(|card| !card.is_tapped() && card.power_toughness.is_some())
        .map(|card| Entity::from_bits(card.id))
        .collect();
    if attackers.is_empty() {
        return None;
    }
    Some(actions::Action::DeclareAttackers(attackers))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::actions;
    use verdigris_rule_engine::turns;

    use crate::{BoardView, EngineHost};

    use super::attack_action;

    #[test]
    fn test_usage() {
        let mut view = BoardView::from(EngineHost::new_two_player());
        let active = view.view.active_seat;
        let bears = view
            .view
            .players
            .first()
            .and_then(|player| player.hand.iter().find(|card| card.name() == "Grizzly Bears"))
            .expect("Grizzly Bears")
            .clone();
        view.view.step = turns::Step::DeclareAttackers;
        view.view.priority_seat = Some(active);
        view.view.players[0].battlefield.push(bears.clone());

        assert_eq!(
            attack_action(&view.view),
            Some(actions::Action::DeclareAttackers(vec![Entity::from_bits(
                bears.id
            )]))
        );
        view.view.step = turns::Step::PrecombatMain;
        assert_eq!(attack_action(&view.view), None);
    }
}
