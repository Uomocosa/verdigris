use atomic_delegate_macros::atomic_delegates;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::testing;

use crate::BoardSnapshot;

pub struct EngineHost {
    pub(crate) game: testing::MockGame,
    pub(crate) players: [testing::TestPlayer; 2],
}

#[atomic_delegates]
impl EngineHost {
    #[must_use]
    pub fn new_two_player() -> Self {}
}

#[atomic_delegates]
impl EngineHost {
    #[must_use]
    pub fn snapshot(&mut self) -> BoardSnapshot {}
}

impl EngineHost {
    #[must_use]
    pub fn submit(
        &mut self,
        player: testing::TestPlayer,
        action: actions::Action,
    ) -> Option<actions::Rejected> {
        let _ = self.game.act(player, action);
        self.game.last_rejection().cloned()
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::actions;

    use super::EngineHost;

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let before = host.snapshot();
        assert_eq!(before.players.len(), 2);
        assert!(before.players.iter().all(|player| player.life == 20));
        assert!(before.players.iter().all(|player| player.hand.len() == 7));

        let [active, _] = host.players;
        let rejected = host.submit(active, actions::Action::PassPriority);
        assert!(rejected.is_none());
        let after = host.snapshot();
        assert!(
            after.priority_player != before.priority_player || after.step != before.step,
            "PassPriority changed neither priority nor step: {before:?} -> {after:?}"
        );
    }
}
