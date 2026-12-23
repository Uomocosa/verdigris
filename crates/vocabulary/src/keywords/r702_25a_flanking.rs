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
/// The trigger is 509.3d (“becomes blocked by a creature”), backed by `BECOME_BLOCKED_BY` on the
/// attacking creature; the blocking creature's missing flanking is a 509.3f characteristic check
/// at the point it becomes a blocking creature. Interacting cards: Chub Toad and Ezuri's Archers
/// (509.3b/c triggers on this event), Devoted Retainer's bushido and Khenra Eternal's afflict
/// (other block triggers), Sidewinder Sliver and Agility (grant flanking, so `with(flanking())`
/// reads current characteristics), and Wall of Tears (608.2k: the blocker is named by the trigger,
/// so its entity id is held in the snapshot). None changes this ability's wording.
///
/// Scope: only declared blockers are performed. The 509.3d words “In addition, it will trigger if
/// a creature is put onto the battlefield blocking that creature” are not implemented — no code
/// path puts a creature onto the battlefield blocking. The 509.3f words “or at the point an effect
/// causes it to block” are likewise unimplemented for effects that do not perform
/// `DeclareBlocker`.
#[must_use]
pub fn flanking() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.25/flanking");

fn abilities() -> Vec<terms::Modification> {
    modifications![whenever(
        THIS.provided(BECOME_BLOCKED_BY & (creature() & !with(flanking())).of(BLOCKING_CREATURE)),
        |block| block.blocker().get(pt!(-1, -1)).until_end_of_turn(),
    )]
}
