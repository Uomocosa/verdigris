use crate::logic;
use crate::terms;

#[must_use]
pub const fn set_life_total(total: u32) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::SetLifeTotal(total),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
