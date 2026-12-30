use crate::logic;
use crate::terms;

/// One thing a rule's [`logic::Outcome`] does. The engine carries these out; a plugin
/// names them with the same words it writes on a card.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Action {
    /// `put(objects).into(zone)`: move these objects into this zone (701.17a, 704.5f).
    Put {
        objects: logic::PutObjects,
        zone: terms::Zone,
    },
    /// 704.5a: this player loses the game.
    LoseGame { player: terms::PlayerId },
    /// This player loses this much life.
    LoseLife {
        player: terms::PlayerId,
        amount: u32,
    },
}
