use crate::logic;
use crate::terms;

#[must_use]
pub fn for_each<R: Into<logic::Effect>>(
    players: logic::Players,
    effect: impl FnOnce(terms::ArgRef) -> R,
) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::ForEachPlayers {
            players,
            effect: Box::new(effect(terms::ArgRef::EachPlayer).into()),
        },
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
