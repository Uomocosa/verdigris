use crate::prelude::*;

/// 702.43a
///
/// Modular represents both a static ability and a triggered ability. “Modular N” means “This
/// permanent enters with N +1/+1 counters on it” and “When this permanent is put into a graveyard
/// from the battlefield, you may put a +1/+1 counter on target artifact creature for each +1/+1
/// counter on this permanent.”
///
/// # Restates
///
/// 702.43b If a creature has multiple instances of modular, each one works separately.
///
/// # Notes
///
/// 608.2h: "for each +1/+1 counter on this permanent" is an Amount read from the source's last
/// known information (the permanent has left the battlefield). `counters_of` uses the one
/// `zones::LastKnown` snapshot that leaves-the-battlefield conditions read, not a second store.
/// 702.43b: each instance contributes its own enters-with and triggered ability.
#[must_use]
pub fn modular(n: i32) -> logic::Keyword {
    debug_assert!(n >= 0, "keyword amount must be non-negative");
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.43/modular");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![
        enters_with(n * PLUS_ONE_PLUS_ONE),
        when(THIS.provided(DIE), |_| {
            YOU.may(
                put_counters(PLUS_ONE_PLUS_ONE, counters_of(PLUS_ONE_PLUS_ONE, THIS))
                    .to(target(1, artifact() & creature())),
            )
        }),
    ]
}
