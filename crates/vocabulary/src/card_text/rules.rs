use crate::terms;

#[must_use]
pub fn may(then: impl Into<terms::Then>) -> terms::Then {
    let mut then = then.into();
    let terms::Then::Effects(effects) = &mut then;
    for effect in effects {
        if effect.may.is_none() {
            effect.may = Some(terms::arg_ref::HOOKED_PLAYER.into());
        }
    }
    then
}
