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

impl GameHistory {
    pub(crate) const fn window_start(&self, window: rules::Window) -> u32 {
        match window {
            rules::Window::ThisTurn | rules::Window::SinceBeginningOfYourLast(_) => 0,
            rules::Window::ThisCombat => self.combat_start_seq,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::rules;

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
}
