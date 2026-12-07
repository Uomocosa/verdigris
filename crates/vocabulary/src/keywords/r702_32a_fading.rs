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
#[must_use]
pub fn fading(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.32/fading");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![
        enters_with(n * FADE),
        at(beginning_of(UPKEEP).of(YOU), |_| {
            (1 * FADE)
                .removed_from(THIS)
                .if_(counters(FADE).of(THIS).is(at_least(1)))
                .otherwise(sacrifice_object(THIS))
        }),
    ]
}
