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
/// known information (the permanent has left the battlefield).
/// `counters(PLUS_ONE_PLUS_ONE).of(THIS)` uses the one `zones::LastKnown` snapshot that
/// leaves-the-battlefield conditions read, not a second store. 702.43b: each instance contributes
/// its own enters-with and triggered ability.
#[keyword("702.43/modular")]
pub fn modular(n: i32) -> logic::Keyword {
    enters_with(n * PLUS_ONE_PLUS_ONE);
    when(THIS.provided(DIE), |_| {
        YOU.may(
            put_counters(Amount::from(counters(PLUS_ONE_PLUS_ONE).of(THIS)) * PLUS_ONE_PLUS_ONE)
                .to(target(1, artifact() & creature())),
        )
    })
}
