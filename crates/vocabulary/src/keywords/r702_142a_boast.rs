use crate::prelude::*;

/// 702.142a A boast ability is a special kind of activated ability. “Boast — [Cost]: [Effect]”
/// means “[Cost]: [Effect]. Activate only if this creature attacked this turn and only once each
/// turn.”
///
/// # See also
///
/// 702.142b Effects may refer to boast abilities. If an effect refers to a creature boasting, it
/// means its boast ability being activated.
///
/// # Notes
///
/// 702.142b is not modelled: no card here refers to boasting. A completed activation is recorded
/// as `Did<Activate>` with `Activate::ABILITY`, so a later BOAST definition can find this ability.
/// The ability index shifts if this object gains an activated ability (602.5c).
#[keyword("702.142/boast")]
pub fn boast(cost: logic::Mana, effect: logic::Effect) -> logic::Keyword {
    activated(cost, effect)
        .only_if(happened(THIS.provided(ATTACK)).within(THIS_TURN))
        .only_once_each_turn()
}
