use crate::prelude::*;

/// 702.127a
///
/// Aftermath is an ability found on some split cards (see rule 709, “Split Cards”). It
/// represents three static abilities. “Aftermath” means “You may cast this half of this
/// split card from your graveyard,” “This half of this split card can’t be cast from any
/// zone other than a graveyard,” and “If this spell was cast from a graveyard, exile it
/// instead of putting it anywhere else any time it would leave the stack.”
///
/// # Notes
///
/// The graveyard permission is a waiver on `events::cast::NOT_IN_HAND` while the spell is
/// in its caster's graveyard (the disturb shape, 702.146a), and the exile is a stack
/// replacement in the flashback shape (702.34a), gated on
/// `was_cast_from(GRAVEYARD)` rather than a paid alternative cost: aftermath
/// is cast for the half's own mana cost (709.3a), not an alternative cost (118.9). A spell
/// already going to exile is not replaced: exiling it instead of exiling it is not a
/// replacement, and the replacement enumeration in the engine skips it.
/// “This half can’t be cast from any zone other than a graveyard” is the
/// `cant_be_cast_from(&any_zone_other_than(GRAVEYARD))` restriction below, applying while
/// the spell is not in its caster's graveyard; Scryfall ruling 2017-04-18: “If another effect
/// allows you to cast a split card with aftermath from any zone other than a graveyard, you can’t
/// cast the half with aftermath.” “Can’t” beats “can” (101.2). The cast gate (`split_half_usable`)
/// evaluates only the chosen half (709.3a: “Only the chosen half is evaluated to see if it can be
/// cast”), so the permission and the restriction above are read from this half alone.
///
/// Bug 5, fixed by tying the permission to the aftermath half: the half without aftermath
/// can now be admitted from a graveyard by a waiver that is not aftermath's own (the gate
/// reads the chosen half's changes, not the whole card's). The same ruling's other case —
/// another effect allowing either half from a graveyard — is still not covered for a waiver
/// held by another object, because no card in the pool grants casting from a graveyard to
/// other cards (`grep` for `NOT_IN_HAND` waivers in `crates/vocabulary/src/testing/`
/// finds none), so no `MockGame` test reaches it; recorded here, not chased (rule 12).
///
/// Known bug, by reading (extends the other-effect case above from the graveyard to every
/// zone): the gate (`split_half_usable`) reads only the chosen half's own keywords, so a
/// permission held by another object — a waiver on `NOT_IN_HAND` from another card — admits
/// neither half from a non-hand zone, although 601.3 allows the cast: “A player can begin to
/// cast a spell only if a rule or effect allows that player to cast it and no rule or effect
/// prohibits that player from casting it.” 709.3a (“Only the chosen half is evaluated to see
/// if it can be cast”) governs the half's own text, not another card's permission; and
/// `form_facts` still asks the whole-card `normal_zone_permission`, so the solver and the
/// gate can disagree. No card in the pool grants casting a split card from another zone, so
/// no `MockGame` test reaches it; recorded here, not chased (rule 12). Proposal: in
/// `split_half_usable`, also read another object's `NOT_IN_HAND` waiver (as
/// `normal_zone_permission` does), still subject to this half's “can’t” above.
///
/// A copy of an aftermath spell (707.10, 709.3c) was not cast from a graveyard, so
/// `CastFromZone` is false for it and it is not exiled instead; no card in the pool
/// copies a spell with aftermath (`grep` for copy-a-spell cards finds none naming a
/// split card), so there is no `MockGame` test for it.
#[keyword(ID)]
pub fn aftermath() -> logic::Keyword {
    THIS.may_be_cast_from(GRAVEYARD);
    THIS.cant_be_cast_from(&any_zone_other_than(GRAVEYARD));
    if_(THIS).would(leave(STACK)).when(was_cast_from(GRAVEYARD).of(THIS)).instead(exile(THIS))
}

pub const ID: terms::KeywordId = terms::KeywordId("702.127a/aftermath");

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::aftermath;

    #[test]
    fn test_usage() {
        let keyword = aftermath();
        assert_eq!(keyword.id, terms::KeywordId("702.127a/aftermath"));
        assert_eq!(
            keyword.abilities().len(),
            3,
            "702.127a: the graveyard permission, the can't-be-cast restriction and the exile instead"
        );
        let _ = logic::Mana::default();
    }
}
