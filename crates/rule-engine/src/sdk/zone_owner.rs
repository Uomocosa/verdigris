use crate::players;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneOwner {
    Player(players::PlayerId),
    Owners,
}

impl From<players::PlayerId> for ZoneOwner {
    fn from(player: players::PlayerId) -> Self {
        Self::Player(player)
    }
}
