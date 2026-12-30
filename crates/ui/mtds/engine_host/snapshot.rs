use bevy::prelude::Entity;
use verdigris_rule_engine::turns;
use verdigris_rule_engine::{BATTLEFIELD, GRAVEYARD, HAND, LIBRARY};

use crate::{BoardSnapshot, CardSnapshot, EngineHost, PlayerSnapshot};

pub fn snapshot(host: &mut EngineHost) -> BoardSnapshot {
    let turn = *host.game.turn();
    let priority = host.game.priority_player();
    let seats = host.players;
    let viewer = seats[0];
    let mut players: [PlayerSnapshot; 2] = seats.map(|player| PlayerSnapshot {
        id: player.into(),
        life: host.game.life(player),
        hand: CardSnapshot::from_zone(&mut host.game, player, HAND, viewer),
        library: CardSnapshot::from_zone(&mut host.game, player, LIBRARY, viewer),
        graveyard: CardSnapshot::from_zone(&mut host.game, player, GRAVEYARD, viewer),
        battlefield: CardSnapshot::from_zone(&mut host.game, player, BATTLEFIELD, viewer),
    });
    let can_attack = turn.step == turns::Step::DeclareAttackers
        && priority.map(|player| *player) == Some(*turn.active);
    for (seat, player) in seats.iter().zip(players.iter_mut()) {
        let id: Entity = (*seat).into();
        for card in &mut player.hand {
            let is_playable = host.action_for_click(id, card, HAND).is_some();
            *card = CardSnapshot::from_engine(
                card.entity,
                card.definition.clone(),
                card.current_power_toughness,
                card.current_characteristics.clone(),
                card.cost_now.clone(),
                Some(&card.counters),
                card.visibility,
                card.is_tapped(),
                is_playable,
            );
        }
        for card in &mut player.battlefield {
            let is_playable = can_attack
                && id == *turn.active
                && !card.is_tapped()
                && card.power_toughness().is_some();
            *card = CardSnapshot::from_engine(
                card.entity,
                card.definition.clone(),
                card.current_power_toughness,
                card.current_characteristics.clone(),
                card.cost_now.clone(),
                Some(&card.counters),
                card.visibility,
                card.is_tapped(),
                is_playable,
            );
        }
    }
    let winner = seats.iter().copied().find(|player| host.game.has_won(*player)).or_else(|| {
        let mut losers = seats.iter().copied().filter(|player| host.game.has_lost(*player));
        let first = losers.next()?;
        losers.next().is_none().then(|| seats.iter().copied().find(|player| *player != first))?
    });
    BoardSnapshot {
        turn_number: turn.number,
        step: turn.step,
        active_player: *turn.active,
        priority_player: priority.map(|player| *player),
        players,
        pending_choice: host.game.pending_choice(),
        winner: winner.map(Entity::from),
        is_game_over: winner.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;
    use crate::testing;
    use crate::testing::PreviewBoardState;

    use super::snapshot;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let board = snapshot(&mut host);
        assert_eq!(board.turn_number, 1);
        assert_eq!(
            board.players.first().map_or(0, |player| player.library.len()),
            20
        );
        assert_eq!(board.pending_choice, None);
        assert_eq!(board.winner, None);
        assert!(!board.is_game_over);
    }

    #[test]
    fn a_creature_that_can_attack_is_marked_actionable() {
        let mut host = testing::engine_for_preview(PreviewBoardState::CanAttack);
        let board = snapshot(&mut host);
        let bears = board.players[0]
            .battlefield
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("Grizzly Bears on the battlefield");
        assert!(bears.is_playable());
    }
}
