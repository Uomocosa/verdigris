use crate::logic;
use crate::terms;

#[must_use]
pub fn lose_life(amount: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::LoseLife(amount.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
