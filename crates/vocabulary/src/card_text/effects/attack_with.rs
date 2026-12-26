use crate::logic;
use crate::terms;

#[must_use]
pub fn attack_with(
    objects: impl Into<terms::ArgRef>,
    player: impl Into<terms::ArgRef>,
) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::BecomeAttacking {
        objects: objects.into(),
        player: player.into(),
    })
}
