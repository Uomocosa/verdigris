use verdigris_rule_engine::testing;

use crate::EngineHost;

pub fn winner(host: &EngineHost, seats: [testing::TestPlayer; 2]) -> Option<testing::TestPlayer> {
    seats.iter().copied().find(|player| host.game.has_won(*player)).or_else(|| {
        let mut losers = seats.iter().copied().filter(|player| host.game.has_lost(*player));
        let first = losers.next()?;
        losers.next().is_none().then(|| seats.iter().copied().find(|player| *player != first))?
    })
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;

    use super::winner;

    #[test]
    fn test_usage() {
        let host = EngineHost::new_two_player();
        assert_eq!(winner(&host, host.players), None);
    }
}
