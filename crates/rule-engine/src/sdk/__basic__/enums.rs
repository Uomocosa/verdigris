use crate::players;
use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Put {
        objects: sdk::PutObjects,
        zone: sdk::ZoneDest,
    },
    LoseGame {
        player: players::PlayerId,
    },
    LoseLife {
        player: players::PlayerId,
        amount: u32,
    },
}
