use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Component, Entity};

use crate::history;
use crate::rules;
use vocabulary::terms;

#[derive(Component, Debug, Clone, Default, PartialEq, Eq)]
pub struct GameHistory {
    pub(crate) next_seq: u32,
    pub(crate) combat_start_seq: u32,
    pub(crate) happened_rows: Vec<history::HappenedRow>,
    pub(crate) was_rows: Vec<history::WasRow>,
    pub(crate) step_starts: Vec<history::StepStart>,
}

#[atomic_delegates]
impl GameHistory {
    pub fn record(
        &mut self,
        turn: u32,
        event: rules::EventId,
        args: &[(rules::ArgId, rules::ArgValue)],
    ) -> u32 {
    }

    pub fn has_activated(
        &self,
        permanent: Entity,
        ability: terms::AbilityIndex,
        limit: terms::ActivationLimit,
        current_turn: u32,
    ) -> bool {
    }
}

#[atomic_delegates]
impl GameHistory {
    pub(crate) fn window_start(&self, window: rules::Window, now: history::Now) -> u32 {}
}

#[cfg(test)]
mod tests {
    use crate::history;
    use crate::players;
    use crate::rules;
    use vocabulary::logic;

    use super::GameHistory;

    #[test]
    fn test_usage() {
        let mut history = GameHistory::default();
        let seq = history.record(
            1,
            rules::EventId("601.2a/cast"),
            &[(rules::ArgId("amount"), rules::ArgValue::Amount(3))],
        );
        assert_eq!(seq, 0);
        assert_eq!(history.happened_rows.len(), 1);
        assert_eq!(history.happened_rows[0].turn, 1);
        assert_eq!(history.happened_rows[0].seq, 0);
        assert_eq!(history.happened_rows[0].event, "601.2a/cast");
        assert_eq!(history.happened_rows[0].arg, "amount");
        assert_eq!(history.happened_rows[0].value, frogmyr::Value::Int(3));
        let second = history.record(
            1,
            rules::EventId("601.2a/cast"),
            &[(rules::ArgId("amount"), rules::ArgValue::Amount(1))],
        );
        assert_eq!(second, 1);
        assert_eq!(history.happened_rows.len(), 2);
    }

    #[test]
    fn window_start_uses_the_previous_upkeep_while_in_your_upkeep() {
        let you = players::PlayerId(bevy::prelude::Entity::from_raw_u32(1).unwrap());
        let mut history = GameHistory::default();
        history.step_starts.push(history::StepStart {
            step: logic::Step::Upkeep,
            active: you,
            turn: 2,
            seq: 7,
        });
        history.step_starts.push(history::StepStart {
            step: logic::Step::Upkeep,
            active: you,
            turn: 5,
            seq: 20,
        });
        let window = rules::Window::SinceBeginningOfYourLast(logic::Step::Upkeep);
        let in_your_upkeep = history::Now {
            you: Some(you),
            active: Some(you),
            step: Some(logic::Step::Upkeep),
            turn: 5,
        };
        assert_eq!(history.window_start(window, in_your_upkeep), 7);
        let outside_your_upkeep = history::Now {
            you: Some(you),
            active: Some(you),
            step: Some(logic::Step::PrecombatMain),
            turn: 5,
        };
        assert_eq!(history.window_start(window, outside_your_upkeep), 20);
    }

    #[test]
    fn window_start_is_zero_without_a_previous_upkeep() {
        let you = players::PlayerId(bevy::prelude::Entity::from_raw_u32(1).unwrap());
        let mut history = GameHistory::default();
        history.step_starts.push(history::StepStart {
            step: logic::Step::Upkeep,
            active: you,
            turn: 5,
            seq: 20,
        });
        let now = history::Now {
            you: Some(you),
            active: Some(you),
            step: Some(logic::Step::Upkeep),
            turn: 5,
        };
        assert_eq!(
            history.window_start(
                rules::Window::SinceBeginningOfYourLast(logic::Step::Upkeep),
                now
            ),
            0
        );
    }

    #[test]
    fn window_start_ignores_another_players_upkeep() {
        let you = players::PlayerId(bevy::prelude::Entity::from_raw_u32(1).unwrap());
        let other = players::PlayerId(bevy::prelude::Entity::from_raw_u32(2).unwrap());
        let mut history = GameHistory::default();
        history.step_starts.push(history::StepStart {
            step: logic::Step::Upkeep,
            active: other,
            turn: 4,
            seq: 11,
        });
        history.step_starts.push(history::StepStart {
            step: logic::Step::Upkeep,
            active: you,
            turn: 2,
            seq: 7,
        });
        let now = history::Now {
            you: Some(you),
            active: Some(you),
            step: Some(logic::Step::Upkeep),
            turn: 5,
        };
        assert_eq!(
            history.window_start(
                rules::Window::SinceBeginningOfYourLast(logic::Step::Upkeep),
                now
            ),
            7
        );
    }
}
