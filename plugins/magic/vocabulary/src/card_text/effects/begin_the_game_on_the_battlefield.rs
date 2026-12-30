use crate::logic;
use crate::terms;

#[must_use]
pub const fn begin_the_game_on_the_battlefield() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::BeginTheGameOnTheBattlefield,
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
