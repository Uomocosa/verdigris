use crate::logic;
use crate::terms;
use crate::{MONSTROUS, PLUS_ONE_PLUS_ONE, THIS};

#[must_use]
pub fn monstrosity(n: i32) -> logic::Effect {
    let is_monstrous = THIS.is(MONSTROUS);
    let counters = logic::Effect::from_kind(logic::Gets::kind(
        terms::KeywordAmount(n) * PLUS_ONE_PLUS_ONE,
    ))
    .object_from(THIS)
    .if_(!is_monstrous.clone());
    counters
        & logic::Effect::from_kind(terms::EffectKind::BecomeDesignation(MONSTROUS))
            .object_from(THIS)
            .if_(!is_monstrous)
}
