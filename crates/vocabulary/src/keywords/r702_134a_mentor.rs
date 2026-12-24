use crate::prelude::*;

/// 702.134a Mentor is a triggered ability. “Mentor” means “Whenever this creature attacks, put a
/// +1/+1 counter on target attacking creature with power less than this creature’s power.”
///
/// # Restates
///
/// 702.134b If a creature has multiple instances of mentor, each triggers separately.
///
/// # See also
///
/// 702.134c An ability that triggers whenever a creature mentors another creature triggers whenever
/// a mentor ability whose source is the first creature and whose target is the second creature
/// resolves.
///
/// 608.2b If the spell or ability specifies targets, it checks whether the targets are still legal.
/// A target that’s no longer in the zone it was in when it was targeted is illegal. Other changes
/// to the game state may cause a target to no longer be legal; for example, its characteristics may
/// have changed or an effect may have changed the text of the spell. If the source of an ability
/// has left the zone it was in, its last known information is used during this process. If all its
/// targets, for every instance of the word “target,” are now illegal, the spell or ability doesn’t
/// resolve. It’s removed from the stack and, if it’s a spell, put into its owner’s graveyard.
/// Otherwise, the spell or ability will resolve normally. Illegal targets, if any, won’t be
/// affected by parts of a resolving spell’s effect for which they’re illegal. Other parts of the
/// effect for which those targets are not illegal may still affect them. If the spell or ability
/// creates any continuous effects that affect game rules (see rule 613.11), those effects don’t
/// apply to illegal targets. If part of the effect requires information about an illegal target,
/// it fails to determine any such information. Any part of the effect that requires that
/// information won’t happen.
#[must_use]
pub fn mentor() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.134/mentor");

fn abilities() -> Vec<terms::Modification> {
    modifications![whenever(THIS.provided(ATTACK), |_| {
        put_counters(1 * PLUS_ONE_PLUS_ONE).to(target(
            1,
            creature() & attacking() & power().is(less_than(power().of(THIS))),
        ))
    })]
}
