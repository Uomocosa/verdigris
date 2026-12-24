use crate::prelude::*;

/// 702.111b
///
/// A creature with menace can’t be blocked except by two or more creatures. (See rule 509,
/// “Declare Blockers Step.”)
///
/// # Restates
///
/// 702.111a Menace is an evasion ability.
///
/// 702.111c Multiple instances of menace on the same creature are redundant.
///
/// # See also
///
/// 509.1b The defending player checks each creature they control to see whether it’s affected by
/// any restrictions (effects that say a creature can’t block, or that it can’t block unless some
/// condition is met). If any restrictions are being disobeyed, the declaration of blockers is
/// illegal.
///
/// 509.1c The defending player checks each creature they control to see whether it’s affected by
/// any requirements (effects that say a creature must block, or that it must block if some
/// condition is met). If the number of requirements that are being obeyed is fewer than the maximum
/// possible number of requirements that could be obeyed without disobeying any restrictions, the
/// declaration of blockers is illegal. If a creature can’t block unless a player pays a cost, that
/// player is not required to pay that cost, even if blocking with that creature would increase the
/// number of requirements being obeyed. If a requirement that says a creature blocks if able during
/// a certain turn refers to a turn with multiple combat phases, the creature blocks if able during
/// each declare blockers step in that turn.
#[must_use]
pub fn menace() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.111/menace");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.111b/blockers");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(blocked())
            .unless(&count(creature_blocking(THIS)).is(at_least(2)))
            .per(BLOCKERS),
    ]
}
