use crate::logic;
use crate::terms;

#[must_use]
pub const fn win_the_game() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::WinTheGame,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
