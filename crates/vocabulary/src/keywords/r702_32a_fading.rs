use crate::prelude::*;

/// 702.32a
///
/// Fading is a keyword that represents two abilities. “Fading N” means “This permanent enters
/// with N fade counters on it” and “At the beginning of your upkeep, remove a fade counter from
/// this permanent. If you can’t, sacrifice the permanent.”
///
/// # Notes
///
/// 614.1c: “enters with N fade counters” is a replacement effect on the move, shared with
/// vanishing's enters-with ability.
///
/// The upkeep ability always triggers (503.1a). At resolution it removes a fade counter if it has
/// one; otherwise the removal is impossible (101.3) and “If you can’t” sacrifices the permanent.
/// Unlike vanishing (702.63a), the “if” is not an intervening-if clause (603.4): it is part of the
/// effect, so it is checked only when the effect is applied.
#[keyword("702.32/fading")]
pub fn fading(n: i32) -> logic::Keyword {
    enters_with(terms::KeywordAmount(n) * FADE);
    at(beginning_of(UPKEEP).of(YOU), |_| {
        remove(1 * FADE).from(THIS).if_you_cant(sacrifice(THIS))
    })
}
