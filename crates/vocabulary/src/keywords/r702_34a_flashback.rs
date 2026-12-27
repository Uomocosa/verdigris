use crate::prelude::*;

/// 702.34a
///
/// Flashback appears on some instants and sorceries. It represents two static abilities: one that
/// functions while the card is in a player’s graveyard and another that functions while the card
/// is on the stack. “Flashback [cost]” means “You may cast this card from your graveyard if the
/// resulting spell is an instant or sorcery spell by paying [cost] rather than paying its mana
/// cost” and “If the flashback cost was paid, exile this card instead of putting it anywhere else
/// any time it would leave the stack.” Casting a spell using its flashback ability follows the
/// rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// The first static ability is the graveyard-cast permission with the alternative cost written
/// on it (`THIS.may_be_cast_from(GRAVEYARD)` with the instant-or-sorcery condition,
/// `.by(pay(mana).rather_than(MANA_COST))`): the permission's condition reaches the cost, so
/// the cost is read at cost lock-in only for an instant or sorcery spell cast from the
/// graveyard. The second
/// static ability is the stack replacement written out in the keyword body: if the flashback
/// cost was paid, the spell is exiled instead of being put anywhere else when it would leave
/// the stack. A spell already going to exile is not replaced: exiling it instead of exiling
/// it is not a replacement, and the replacement enumeration in the engine skips it.
///
/// An announced `CastForm::Alternative(702.34a/flashback, 0)` (601.2b “announces their
/// intentions to pay ... alternative cost”) is recorded on the spell in `r601_2a` and
/// `r601_2c` takes exactly that cost; an `Alternative` naming a keyword with no cost
/// usable from the card's zone is refused there. Legality turns on the announced
/// form (601.3e): a `CastForm::Normal` cast from the graveyard is refused in `r601_2a`
/// (only the flashback cost allows casting from there), so the zone inference in
/// `r601_2c` no longer casts a graveyard spell for its flashback cost; an announced
/// form selects its cost by keyword id when a card has two usable from one zone
/// (flashback + escape, 702.138a).
#[keyword("702.34a/flashback")]
pub fn flashback(mana: logic::Mana) -> logic::Keyword {
    THIS.may_be_cast_from(GRAVEYARD)
        .if_(spell_being_cast().is_a(instant() | sorcery()))
        .by(pay(mana).rather_than(MANA_COST));
    // 702.34a: "If the flashback cost was paid, exile this card instead of putting it anywhere
    // else any time it would leave the stack."
    if_(THIS).would(leave(STACK)).when(cost(ID).was_paid()).instead(exile(THIS))
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::flashback;

    #[test]
    fn test_usage() {
        let keyword = flashback(cost![2, U]);
        assert_eq!(keyword.id, terms::KeywordId("702.34a/flashback"));
        let alternative = keyword.alternative_cost().unwrap();
        assert_eq!(alternative.id, terms::KeywordId("702.34a/flashback"));
        assert_eq!(alternative.pay.mana, cost![2, U]);
        assert_eq!(alternative.from, Some(terms::ZoneName::Graveyard));
        assert!(
            alternative.condition.is_some(),
            "702.34a: only an instant or sorcery spell may be cast with flashback"
        );
        assert_eq!(keyword.abilities().len(), 2);
    }
}
