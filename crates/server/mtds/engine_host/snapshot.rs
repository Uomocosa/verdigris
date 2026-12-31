use bevy::prelude::Entity;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::turns;
use verdigris_rule_engine::{BATTLEFIELD, COMMAND_ZONE, EXILE, GRAVEYARD, HAND, LIBRARY};

use crate::{BoardSnapshot, CardSnapshot, EngineHost, PlayerSnapshot};

pub fn snapshot(host: &mut EngineHost, viewer_seat: usize) -> BoardSnapshot {
    let turn = *host.game.turn();
    let priority = host.game.priority_player();
    let seats = host.players;
    let viewer = seats.get(viewer_seat).copied().unwrap_or(seats[0]);
    let mut players: [PlayerSnapshot; 2] = seats.map(|player| PlayerSnapshot {
        id: player.into(),
        life: host.game.life(player),
        mana_pool: host.game.mana_pool(player),
        hand: CardSnapshot::from_zone(&mut host.game, player, HAND, viewer),
        library: CardSnapshot::from_zone(&mut host.game, player, LIBRARY, viewer),
        graveyard: CardSnapshot::from_zone(&mut host.game, player, GRAVEYARD, viewer),
        exile: CardSnapshot::from_zone(&mut host.game, player, EXILE, viewer),
        command_zone: CardSnapshot::from_zone(&mut host.game, player, COMMAND_ZONE, viewer),
        battlefield: CardSnapshot::from_zone(&mut host.game, player, BATTLEFIELD, viewer),
    });
    let can_attack = turn.step == turns::Step::DeclareAttackers
        && priority.map(|player| *player) == Some(*turn.active);
    let stack_empty = host.game.stack().is_empty();
    let [seat_zero, seat_one] = seats;
    let [first_seat, second_seat] = &players;
    let availables = [
        EngineHost::available_mana(host, seat_zero, &first_seat.battlefield),
        EngineHost::available_mana(host, seat_one, &second_seat.battlefield),
    ];
    for (seat, player) in seats.iter().enumerate().zip(players.iter_mut()) {
        let (seat, seat_player) = seat;
        let id: Entity = (*seat_player).into();
        let available = availables.get(seat).copied().unwrap_or([0; 6]);
        for card in &mut player.hand {
            let cost = card.cost_now.clone().unwrap_or_else(|| card.mana_cost());
            let own_main = id == *turn.active
                && matches!(
                    turn.step,
                    turns::Step::PrecombatMain | turns::Step::PostcombatMain
                );
            let timing_allows = card.is_instant() || card.has_flash() || (own_main && stack_empty);
            let is_playable = card.definition.is_some()
                && timing_allows
                && host.action_for_click(id, card, HAND).is_some()
                && (card.is_land() || EngineHost::can_afford(&cost, available));
            let origin = card.origin_entity;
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
            card.origin_entity = origin;
        }
        for card in &mut player.battlefield {
            let is_playable = can_attack
                && id == *turn.active
                && !card.is_tapped()
                && card.power_toughness().is_some();
            let origin = card.origin_entity;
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
            card.origin_entity = origin;
            card.attacking_seat =
                host.game.get::<cards::Attacking>(card.entity).and_then(|attack| {
                    seats
                        .iter()
                        .position(|seat| Entity::from(*seat) == **attack)
                        .map(|seat| u32::try_from(seat).unwrap_or(u32::MAX))
                });
            card.blocking_id = host
                .game
                .get::<cards::Blocking>(card.entity)
                .and_then(|blocking| blocking.attackers().first().copied())
                .map(Entity::to_bits);
        }
    }
    let stack = host.stack_snapshot(seats);
    let winner = host.winner(seats);
    BoardSnapshot {
        turn_number: turn.number,
        step: turn.step,
        active_player: *turn.active,
        priority_player: priority.map(|player| *player),
        players,
        pending_choice: host.game.pending_choice(),
        winner: winner.map(Entity::from),
        is_game_over: winner.is_some(),
        stack,
    }
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::snapshot;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let board = snapshot(&mut host, 0);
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
    fn a_seat_sees_its_own_hand_and_not_the_other_seats() {
        let mut host = EngineHost::new_two_player();
        let for_second = host.snapshot(1);
        assert!(
            for_second.players[1].hand.iter().all(|card| card.definition.is_some()),
            "seat 2 sees its own hand face up"
        );
        assert!(
            for_second.players[0].hand.iter().all(|card| card.definition.is_none()),
            "seat 2 does not see seat 1's hand"
        );
        assert!(
            for_second
                .players
                .iter()
                .all(|seat| seat.library.iter().all(|card| card.definition.is_none())),
            "no seat sees a library"
        );
        let for_first = host.snapshot(0);
        assert!(
            for_first.players[0].hand.iter().all(|card| card.definition.is_some()),
            "seat 1 still sees its own hand face up, as on the desktop"
        );
    }

    #[test]
    fn a_creature_that_can_attack_is_marked_actionable() {
        use bevy::prelude::Entity;
        use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let mut host = EngineHost { game, players };
        host.game.tick();
        let [player, _] = host.players;
        for _ in 0..100 {
            let board = host.snapshot(0);
            if board.turn_number >= 3
                && board.active_player == Entity::from(player)
                && board.step == turns::Step::DeclareAttackers
            {
                break;
            }
            host.pass_all();
        }
        let board = snapshot(&mut host, 0);
        let bears = board.players[0]
            .battlefield
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("Grizzly Bears on the battlefield");
        assert!(bears.is_playable());
    }

    #[test]
    fn a_hand_card_glows_only_when_its_cost_can_be_paid() {
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{
            FOREST, GIANT_GROWTH, GRIZZLY_BEARS, MURDER, MockGame, P1, P2,
        };

        let (game, players) = MockGame::new([
            P1.battlefield([FOREST, FOREST])
                .hand([GIANT_GROWTH, FOREST, GRIZZLY_BEARS, MURDER])
                .mana_pool(mana![G, G]),
            P2,
        ]);
        let mut host = EngineHost { game, players };
        host.game.tick();
        let board = host.snapshot(0);
        let hand = &board.players[0].hand;
        let growth = hand
            .iter()
            .find(|card| card.name() == "Giant Growth")
            .expect("Giant Growth in the busy hand");
        assert!(growth.is_playable(), "green mana is in the pool");
        let forest =
            hand.iter().find(|card| card.name() == "Forest").expect("Forest in the busy hand");
        assert!(
            forest.is_playable(),
            "a land in its own main phase with an empty stack"
        );
        let bears = hand
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("Grizzly Bears in the busy hand");
        assert!(
            bears.is_playable(),
            "a noninstant spell in its own main phase, cost payable"
        );
        let murder =
            hand.iter().find(|card| card.name() == "Murder").expect("Murder in the busy hand");
        assert!(!murder.is_playable(), "no black mana anywhere");
    }

    #[test]
    fn a_land_and_a_creature_do_not_glow_in_combat_but_a_flash_creature_and_an_instant_do() {
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{
            AMBUSH_VIPER, FOREST, GIANT_GROWTH, GRIZZLY_BEARS, MockGame, P1, P2,
        };
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
            P1.hand([FOREST, GRIZZLY_BEARS, AMBUSH_VIPER, GIANT_GROWTH]).mana_pool(mana![G, G]),
            P2,
        ]);
        let mut host = EngineHost { game, players };
        host.game.tick();
        for _ in 0..100 {
            let board = host.snapshot(0);
            if board.step == turns::Step::DeclareAttackers
                && board.priority_player == Some(board.players[0].id)
            {
                break;
            }
            host.pass_all();
        }
        let board = host.snapshot(0);
        assert_eq!(board.step, turns::Step::DeclareAttackers);
        let hand = &board.players[0].hand;
        let by_name = |name: &str| hand.iter().find(|card| card.name() == name).expect(name);
        assert!(
            !by_name("Forest").is_playable(),
            "305.1: lands only in a main phase"
        );
        assert!(
            !by_name("Grizzly Bears").is_playable(),
            "117.1a: a noninstant spell only in a main phase"
        );
        assert!(
            by_name("Ambush Viper").is_playable(),
            "702.8a: flash casts any time"
        );
        assert!(
            by_name("Giant Growth").is_playable(),
            "117.1a: an instant casts any time"
        );
    }

    #[test]
    fn a_land_and_a_creature_do_not_glow_on_the_opponents_turn() {
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS, MockGame, P1, P2};
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
            P1.hand([FOREST, GRIZZLY_BEARS]).mana_pool(mana![G, G]),
            P2.active().hand([FOREST, GRIZZLY_BEARS]).mana_pool(mana![G, G]),
        ]);
        let mut host = EngineHost { game, players };
        host.game.tick();
        for _ in 0..100 {
            let board = host.snapshot(0);
            if board.step == turns::Step::PrecombatMain
                && board.priority_player == Some(board.players[1].id)
            {
                break;
            }
            host.pass_all();
        }
        let board = host.snapshot(0);
        assert_eq!(board.priority_player, Some(board.players[1].id));
        let mine = &board.players[0].hand;
        let mine_forest =
            mine.iter().find(|card| card.name() == "Forest").expect("Forest in the first hand");
        assert!(
            !mine_forest.is_playable(),
            "305.1: a land only on its owner's turn"
        );
        let mine_bears = mine
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("Grizzly Bears in the first hand");
        assert!(
            !mine_bears.is_playable(),
            "117.1a: a main phase of their own turn"
        );
        let board = host.snapshot(1);
        let theirs = &board.players[1].hand;
        let their_forest =
            theirs.iter().find(|card| card.name() == "Forest").expect("Forest in the second hand");
        assert!(
            their_forest.is_playable(),
            "the active player's land in their main phase"
        );
        let their_bears = theirs
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("Grizzly Bears in the second hand");
        assert!(
            their_bears.is_playable(),
            "the active player's creature in their main phase"
        );
    }
}
