use crate::prelude::*;

/// 702.25a
///
/// Flanking is a triggered ability that triggers during the declare blockers step. (See rule 509,
/// “Declare Blockers Step.”) “Flanking” means “Whenever this creature becomes blocked by a creature
/// without flanking, the blocking creature gets -1/-1 until end of turn.”
///
/// # Restates
///
/// 702.25b
///
/// If a creature has multiple instances of flanking, each triggers separately.
///
/// # Notes
///
/// Interacting cards: Chub Toad and Ezuri's Archers (block triggers with THIS /
/// `BLOCKED_CREATURE`), Devoted Retainer's bushido and Khenra Eternal's afflict (other block
/// triggers), Sidewinder Sliver and Agility (grant flanking, so `with(flanking())` reads current
/// characteristics), and Wall of Tears (608.2k: the blocker is named by the trigger, so its entity
/// id is held in the snapshot). None changes this ability's wording.
#[must_use]
pub fn flanking() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.25/flanking");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        whenever(
            (creature()
                & !with(flanking())
                & logic::Filter::from_condition(points_to::<Blocking>(THIS)))
            .provided(BLOCKS_A_CREATURE),
            |block| block.blocker().get(pt!(-1, -1)),
        )
        .into(),
    ]
}
