use crate::logic;
use crate::terms;

#[must_use]
pub const fn shuffle(zone: terms::Zone) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Shuffle { zone },
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
