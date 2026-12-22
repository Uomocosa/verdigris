use crate::prelude::*;

/// 702.102a
///
/// Fuse is a static ability found on some split cards (see rule 709, “Split Cards”) that
/// applies while the card with fuse is in a player’s hand. If a player casts a split card
/// with fuse from their hand, the player may choose to cast both halves of that split card
/// rather than choose one half. This choice is made before putting the split card with fuse
/// onto the stack. The resulting spell is a fused split spell.
///
/// # Notes
///
/// Casting both halves is `CastForm::Fused`: its considered definition is the two halves
/// combined (702.102b, 709.4d), so the total cost includes each half’s mana cost
/// (702.102c) and, as the fused spell resolves, the left half’s instructions are followed
/// and then the right half’s (702.102d) — the combined spell effect is the left effect
/// with the right effect’s instructions after it. `Fused` is usable only from hand, only
/// on a split card that has fuse (702.102a).
///
/// 702.102b A fused split spell has the combined characteristics of its two halves. (See
/// rule 709.4.)
///
/// 702.102c The total cost of a fused split spell includes the mana cost of each half.
///
/// 702.102d As a fused split spell resolves, the controller of the spell follows the
/// instructions of the left half and then follows the instructions of the right half.
///
/// Differences from the CR, recorded not chased (rule 12):
///
/// - A fused spell asks at most one target requirement: the combined effect keeps the left half’s
///   target, or the right half’s when the left has none, and a second, different target of the
///   other half is dropped. The CR chooses targets per half (601.2c): e.g. Wear // Tear fused may
///   destroy an artifact and an enchantment. No fused test card chooses two different targets today
///   (Alive // Well needs none); the fix is the general multi-target asking of 601.2c, which no
///   spell uses yet.
/// - The instructions of one effect are performed in one batch, so a fused spell’s right half reads
///   game information (a count, a filter) as it was before the left half’s instructions took
///   effect, although 702.102d follows the left half and then the right. Ignored test
///   `fused_left_then_right_counts_the_new_centaur` (`r601_2a_cast.rs`) records it: Alive’s Centaur
///   is not counted by Well. This is the general batch performing of an effect’s instructions, not
///   split-specific.
/// - 709.5 (split cards with a shared type line: Rooms, unlocked halves) is not modelled: a shared
///   type line is carried on the definition and each half is considered with it, but there are no
///   unlocked designations and no unlock special action (709.5c–e). No Room card is in the pool
///   today. 709.3c (copies of split cards) is carried on spell copies (the split cast marker) but a
///   copy of a split permanent is not.
#[must_use]
pub fn fuse() -> logic::Keyword {
    logic::Keyword::from_plain(ID, Vec::new)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.102a/fuse");

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::fuse;

    #[test]
    fn test_usage() {
        let keyword = fuse();
        assert_eq!(keyword.id, terms::KeywordId("702.102a/fuse"));
        assert_eq!(keyword.abilities(), Vec::new());
        let _ = logic::Cost::default();
    }
}
