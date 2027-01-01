use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::testing;

use crate::{BoardSnapshot, CardSnapshot, StackSnapshot};

pub struct EngineHost {
    pub game: testing::MockGame,
    pub players: [testing::TestPlayer; 2],
}

#[atomic_delegates]
impl EngineHost {
    #[must_use]
    pub fn new_two_player() -> Self {}
}

#[atomic_delegates]
impl EngineHost {
    #[must_use]
    pub fn snapshot(&mut self, viewer_seat: usize) -> BoardSnapshot {}
}

impl EngineHost {
    #[must_use]
    pub fn acting_player(&self) -> Option<testing::TestPlayer> {
        let holder = self.game.priority_player()?;
        self.players.into_iter().find(|player| *holder == Entity::from(*player))
    }

    pub fn pass_all(&mut self) -> Option<actions::Rejected> {
        let result = self.game.pass_priority_all();
        result.err().and_then(|_| self.game.last_rejection().cloned())
    }

    #[must_use]
    pub fn submit(
        &mut self,
        player: testing::TestPlayer,
        action: actions::Action,
    ) -> Option<actions::Rejected> {
        let before = self.game.rejection_count();
        let _ = self.game.act(player, action);
        (self.game.rejection_count() > before).then(|| self.game.last_rejection().cloned())?
    }
}

#[atomic_delegates]
impl EngineHost {
    pub(crate) fn stack_snapshot(&mut self, seats: [testing::TestPlayer; 2]) -> Vec<StackSnapshot> {
    }

    pub(crate) fn winner(&self, seats: [testing::TestPlayer; 2]) -> Option<testing::TestPlayer> {}

    #[must_use]
    pub(crate) fn available_mana(
        host: &EngineHost,
        seat_player: testing::TestPlayer,
        battlefield: &[CardSnapshot],
    ) -> [u32; 6] {
    }

    pub(crate) fn take_generic(counts: &mut [u32; 6], amount: u32) -> bool {}

    pub(crate) fn take_one(counts: &mut [u32; 6], first: usize, second: usize) -> bool {}

    pub(crate) fn can_afford(cost: &[cards::ManaSymbol], available: [u32; 6]) -> bool {}
}

impl EngineHost {
    pub(crate) const fn mana_index(color: cards::Color) -> usize {
        match color {
            cards::Color::White => 0,
            cards::Color::Blue => 1,
            cards::Color::Black => 2,
            cards::Color::Red => 3,
            cards::Color::Green => 4,
        }
    }

    pub(crate) const fn symbol_colors(symbol: cards::ManaSymbol) -> (usize, usize) {
        match symbol {
            cards::ManaSymbol::White => (0, usize::MAX),
            cards::ManaSymbol::Blue => (1, usize::MAX),
            cards::ManaSymbol::Black => (2, usize::MAX),
            cards::ManaSymbol::Red => (3, usize::MAX),
            cards::ManaSymbol::Green => (4, usize::MAX),
            cards::ManaSymbol::Colorless => (5, usize::MAX),
            cards::ManaSymbol::Hybrid(one, other)
            | cards::ManaSymbol::PhyrexianHybrid(one, other) => {
                (Self::mana_index(one), Self::mana_index(other))
            }
            cards::ManaSymbol::ColorlessHybrid(color) => (5, Self::mana_index(color)),
            cards::ManaSymbol::Phyrexian(color) => (Self::mana_index(color), usize::MAX),
            _ => (usize::MAX, usize::MAX),
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::actions;
    use verdigris_rule_engine::testing::{GRIZZLY_BEARS, P1, P2};
    use verdigris_rule_engine::testing::{MockGame, TestPlayer};
    use verdigris_rule_engine::turns;

    use crate::EngineHost;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let before = host.snapshot(0);
        assert_eq!(before.players.len(), 2);
        assert!(before.players.iter().all(|player| player.life == 20));
        assert!(before.players.iter().all(|player| player.hand.len() == 7));

        let [active, _] = host.players;
        let rejected = host.submit(active, actions::Action::PassPriority);
        assert!(rejected.is_none());
        let after = host.snapshot(0);
        assert!(
            after.priority_player != before.priority_player || after.step != before.step,
            "PassPriority changed neither priority nor step: {before:?} -> {after:?}"
        );
    }

    #[test]
    fn a_bear_attacks_on_a_later_turn() {
        let (game, players) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let mut host = EngineHost { game, players };
        host.game.tick();
        let [player, opponent] = host.players;
        let advance_to_attackers = |host: &mut EngineHost, player: TestPlayer| {
            for _ in 0..100 {
                let board = host.snapshot(0);
                if board.turn_number >= 3
                    && board.active_player == Entity::from(player)
                    && board.step == turns::Step::DeclareAttackers
                {
                    return;
                }
                host.pass_all();
            }
            panic!("did not reach turn 3, DeclareAttackers");
        };
        advance_to_attackers(&mut host, player);

        let bears = host
            .snapshot(0)
            .players
            .first()
            .and_then(|seat| seat.battlefield.iter().find(|card| card.name() == "Grizzly Bears"))
            .expect("Grizzly Bears")
            .clone();
        let action = actions::Action::DeclareAttackers(vec![bears.entity]);
        let seat = host.acting_player().expect("P1 holds priority");
        assert_eq!(seat, player);
        assert_eq!(host.submit(seat, action), None);
        assert!(host.game.is_attacking(bears.entity));

        for _ in 0..100 {
            if host.snapshot(0).players.last().expect("P2").life == 18 {
                break;
            }
            host.pass_all();
        }
        assert_eq!(host.snapshot(0).players.last().expect("P2").life, 18);
        assert_eq!(host.snapshot(0).players.first().expect("P1").life, 20);
        assert_eq!(Entity::from(opponent), host.snapshot(0).players[1].id);
    }

    #[test]
    fn bears_win_a_full_hot_seat_game() {
        let (game, players) = MockGame::builder().turn(4, turns::Step::PrecombatMain).players([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS]).hand([GRIZZLY_BEARS; 8]),
            P2.life(4),
        ]);
        let mut host = EngineHost { game, players };
        host.game.tick();
        let [attacker, defender] = host.players;
        let mut discards_answered = 0;
        let mut steps = 0;

        loop {
            assert!(
                steps < 120,
                "game never reached attackers: {:?}",
                host.snapshot(0)
            );
            steps += 1;
            let board = host.snapshot(0);
            if board.is_game_over {
                break;
            }
            if let Some(choice) = &board.pending_choice {
                let chooser: Entity = *choice.player();
                let card = board
                    .players
                    .iter()
                    .find(|seat| seat.id == chooser)
                    .and_then(|seat| seat.hand.last())
                    .expect("a card in the chooser's hand")
                    .clone();
                let player = host
                    .players
                    .into_iter()
                    .find(|seat| Entity::from(*seat) == chooser)
                    .expect("the chooser is seated");
                let _rejection = host.submit(player, actions::Action::Choose(vec![card.entity]));
                assert!(
                    host.game.pending_choice().is_none(),
                    "the discard answer cleared the choice"
                );
                discards_answered += 1;
                continue;
            }
            if board.turn_number >= 5
                && board.step == turns::Step::DeclareAttackers
                && board.active_player == Entity::from(attacker)
                && board.priority_player == Some(Entity::from(attacker))
            {
                break;
            }
            host.pass_all();
        }

        assert!(
            discards_answered >= 1,
            "at least one cleanup discard was answered"
        );
        let board = host.snapshot(0);
        let attackers: Vec<Entity> = board.players[0]
            .battlefield
            .iter()
            .filter(|card| !card.is_tapped() && card.power_toughness().is_some())
            .map(|card| card.entity)
            .collect();
        assert!(!attackers.is_empty(), "the Bears can attack");
        let action = actions::Action::DeclareAttackers(attackers);
        assert_eq!(host.submit(attacker, action), None);
        for _ in 0..60 {
            if host.snapshot(0).is_game_over {
                break;
            }
            host.pass_all();
        }
        let final_board = host.snapshot(0);
        assert!(final_board.is_game_over);
        assert_eq!(final_board.winner, Some(Entity::from(attacker)));
        assert!(host.game.has_won(attacker));
        assert!(host.game.has_lost(defender));
        assert!(host.game.life(defender) <= 0);
    }
}
