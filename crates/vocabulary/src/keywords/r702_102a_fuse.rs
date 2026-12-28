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
/// The line below says it in the CR's words: `YOU.may(cast_both_halves(THIS)`
/// `.functions_in(HAND))` — the player may choose to cast both halves rather than
/// choose one half, before putting the card on the stack, and the ability applies
/// while the card is in a player's hand (702.102a). It carries no cost: a fused
/// split spell's total cost includes each half's mana cost (702.102c), paid as the
/// combined definition's mana cost, so there is no alternative cost for
/// `cast_form` to decode. The engine reads the written `CastBothHalves` carrier
/// (`CardDefinition::has_fuse`), never this keyword's id.
///
/// Casting both halves is `CastForm::Fused`: its considered definition is the two halves
/// combined (702.102b, 709.4d), so the total cost includes each half’s mana cost
/// (702.102c) and, as the fused spell resolves, the left half’s instructions are followed
/// and then the right half’s (702.102d) — the combined spell effect is the left effect
/// with the right effect as its `then` follow-up. `Fused` is usable only from hand, only
/// on a split card that has fuse (702.102a). `cast_form.rs` names no keyword id for
/// this form: fuse is announced as `CastForm::Fused` itself (like `SplitHalf`), because
/// 702.102a is a choice of both halves before putting the card on the stack, not an
/// alternative cost for `cast_form` to decode.
///
/// 702.102b A fused split spell has the combined characteristics of its two halves. (See
/// rule 709.4.)
///
/// 702.102c The total cost of a fused split spell includes the mana cost of each half.
///
/// 702.102d As a fused split spell resolves, the controller of the spell follows the
/// instructions of the left half and then follows the instructions of the right half.
///
/// Each half keeps its own target requirement: casting a fused spell asks a target for
/// each half that has one, in order, each against its own half’s restriction (601.2c),
/// and resolution takes them in the same order, each re-checked at its own instruction
/// (608.2b). Wear // Tear fused therefore destroys an artifact and an enchantment, and
/// one half’s illegal target does not stop the other half. The right half is the left
/// half’s `then` follow-up, so resolution settles between the halves and the right half
/// reads the game as the left half left it (702.102d): fused Alive // Well’s Well counts
/// Alive’s new Centaur. Tokens created by one instruction enter the battlefield before
/// the next instruction of the same resolution (608.2c), not only between fused halves.
///
/// Difference from the CR, recorded not chased (rule 12):
///
/// - A fused half with an “up to” target requirement (`min` 0) that chose fewer targets than its
///   `count` cannot be told apart from the next half’s targets in the chosen list, so the halves’
///   targets could be misassigned. No pool card has one (Wear // Tear: one target each, both
///   required).
/// - 709.5 (split cards with a shared type line: Rooms, unlocked halves) is not modelled: a shared
///   type line is carried on the definition and each half is considered with it, but there are no
///   unlocked designations and no unlock special action (709.5c–e). No Room card is in the pool
///   today. 709.3c (copies of split cards) is carried on spell copies (the split cast marker) but a
///   copy of a split permanent is not.
#[keyword("702.102a/fuse")]
pub fn fuse() -> logic::Keyword {
    YOU.may(cast_both_halves(THIS).functions_in(HAND))
}
