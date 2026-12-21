use crate::prelude::*;

/// 702.55a
///
/// Haunt is a triggered ability. “Haunt” on a permanent means “When this permanent is put into a
/// graveyard from the battlefield, exile it haunting target creature.” “Haunt” on an instant or
/// sorcery spell means “When this spell is put into a graveyard during its resolution, exile it
/// haunting target creature.”
///
/// 702.55b Cards that are in the exile zone as the result of a haunt ability “haunt” the creature
/// targeted by that ability. The phrase “creature it haunts” refers to the object targeted by the
/// haunt ability, regardless of whether or not that object is still a creature.
///
/// 702.55c Triggered abilities of cards with haunt that refer to the haunted creature can trigger
/// in the exile zone.
///
/// # Notes
///
/// The spell form (the second sentence of 702.55a) triggers only on the move 608.2n makes:
/// `PUT_INTO_GRAVEYARD_DURING_RESOLUTION` is a stack-to-graveyard move caused by resolution,
/// so a countered spell (701.6a), a spell put into the graveyard because its targets are
/// illegal (608.2b), and a spell exiled instead of put into a graveyard (for example 702.88a
/// rebound, or a replacement effect under 614.6) never match it. A copy of the spell is
/// despawned by 608.2n without such a move, so nothing haunts.
///
/// 702.55b “regardless of whether or not that object is still a creature”: the haunted filter
/// is `permanent()` and `DIE`, not `creature()`, so a haunted object put into a graveyard as a
/// noncreature triggers it. No test reaches that case: searching the test cards for
/// `turn_face_down` finds only Cyber Conversion, which makes a face-down creature (still a
/// creature), and for a land-destroying or creature-removing effect finds none in the pool.
///
/// A token with haunt (702.55a through Replication Technique) dies and its trigger still asks
/// for a target, but the token ceases to exist in the graveyard (704.5d), so the exile on
/// resolution finds no object and makes no link: nothing haunts. Tested in
/// `a_token_blind_hunter_dies_without_haunting`.
///
/// Blind Hunter's second line (“When this creature enters or the creature it haunts dies”) is
/// two triggers sharing one effect, not one `ENTER | DIE` trigger: 113.6k speaks of two trigger
/// conditions of one ability, and a single union trigger would also fire on `THIS` dying
/// (crossing the subjects with the definitions), draining when Blind Hunter itself dies.
pub const HAUNTING: terms::Designation = terms::Designation("702.55/haunting");

#[must_use]
pub fn haunt() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.55/haunt");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        when(THIS.provided(DIE), |died| {
            exile(died.new_object())
                .to(target(1, creature()))
                .then(|created| linked(created.new_object(), terms::ArgRef::Chosen, HAUNTING))
        }),
        when(
            THIS.provided(PUT_INTO_GRAVEYARD_DURING_RESOLUTION),
            |moved| {
                exile(moved.new_object())
                    .to(target(1, creature()))
                    .then(|created| linked(created.new_object(), terms::ArgRef::Chosen, HAUNTING))
            }
        )
    ]
}
