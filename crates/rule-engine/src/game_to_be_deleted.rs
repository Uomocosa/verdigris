use bevy::ecs::system::SystemParam;
use bevy::prelude::Query;

use crate::players;
use crate::turns;

#[derive(SystemParam, Clone, Copy)]
pub struct GameToBeDeleted<'w, 's> {
    pub(crate) players: players::Players<'w, 's>,
    turn_state: Query<'w, 's, &'static turns::TurnState>,
}

#[rustfmt::skip]
impl GameToBeDeleted<'_, '_> {
    #[must_use]
    pub fn is_a_draw(&self) -> bool { self.players.is_a_draw_for_anyone() && self.players.still_in_the_game().is_empty() }

    #[must_use]
    pub fn is_over(&self) -> bool { self.players.has_anyone_won() || self.is_a_draw() }

    #[must_use]
    pub fn players_who_left(&self) -> Vec<players::PlayerId> { self.players.players_who_left() }
}

impl GameToBeDeleted<'_, '_> {
    #[must_use]
    pub fn turn(&self) -> turns::TurnView<'_> {
        let Ok(state) = self.turn_state.single_inner() else {
            return turns::TurnView(None);
        };
        turns::TurnView(Some(state))
    }
}

impl GameToBeDeleted<'_, '_> {
    #[must_use]
    pub fn priority_holder(&self) -> Option<players::PlayerView<'_, '_>> {
        let holder = self.turn_state.single_inner().ok()?.priority.holder?;
        Some(self.players.view(holder))
    }

    #[must_use]
    pub fn active_player(&self) -> Option<players::PlayerView<'_, '_>> {
        let active = self.turn_state.single_inner().ok()?.turn.active;
        if self.players.is_still_in_the_game(active) {
            Some(self.players.view(active))
        } else {
            None
        }
    }

    #[must_use]
    pub fn players_in_apnap_order(&self) -> Vec<players::PlayerId> {
        let Some(active) = self.active_player() else {
            return Vec::new();
        };
        let Ok(order) = self.players.turn_order.single_inner() else {
            return Vec::new();
        };
        order
            .starting_from(active.id)
            .filter(|candidate| self.players.is_still_in_the_game(*candidate))
            .collect()
    }
}

#[cfg(test)]
#[path = "../tests/keywords/mod.rs"]
mod keyword_tests;

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::GameToBeDeleted;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1, P2]);
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: GameToBeDeleted| {
                assert_eq!(answers.active_player().map(|player| player.id), Some(p1.id));
                assert_eq!(answers.turn().step(), Some(turns::Step::PrecombatMain));
                assert!(answers.turn().is_first_turn());
                assert_eq!(
                    answers.priority_holder().map(|player| player.id),
                    Some(p1.id)
                );
            })
            .unwrap();
    }

    #[test]
    fn active_player_is_none_when_the_active_player_lost() -> TestResult {
        let (mut game, [p1, _p2, _p3]) = MockGame::new([P1.life(0), P2, P3]);
        game.play([p1.pass_priority()])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: GameToBeDeleted| {
                assert!(answers.active_player().is_none());
            })
            .unwrap();
        Ok(())
    }
}
