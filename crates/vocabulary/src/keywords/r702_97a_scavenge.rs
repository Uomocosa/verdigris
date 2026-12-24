use crate::prelude::*;

/// 702.97a Scavenge is an activated ability that functions only while the card with scavenge is in
/// a graveyard.
///
/// “Scavenge [cost]” means “[Cost], Exile this card from your graveyard: Put a number of +1/+1
/// counters equal to the power of the card you exiled on target creature. Activate only as a
/// sorcery.”
#[keyword("702.97/scavenge")]
pub fn scavenge(cost: logic::Cost) -> logic::Keyword {
    activated(
        cost & exile_this(),
        put_counters(power().of(THIS) * PLUS_ONE_PLUS_ONE).to(target(1, creature())),
    )
    .from(GRAVEYARD)
    .only_as_a_sorcery()
}
