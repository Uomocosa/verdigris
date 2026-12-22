use crate::prelude::*;

/// 702.183a
///
/// Tiered is a static ability found on some modal spells (see rule 700.2) that applies while the
/// spell is on the stack. Tiered means “Choose one. As an additional cost to cast this spell, pay
/// the cost associated with that mode.”
///
/// # Notes
///
/// The keyword itself carries no cost data: each mode's own cost (700.2h: “Some modal spells have
/// one or more modes with a cost listed before the effect of that mode. This indicates that the
/// mode has an additional cost that must be paid as the spell is cast if that mode is chosen”)
/// is written before that mode in the spell's `terms::Modes::mode_costs`, as
/// `terms::AdditionalCost::for_chosen_mode` with this keyword's id, and “Choose one” is the
/// modes' `ModeCount::one`. Choosing the mode is itself the announcement (601.2b), so no `MAY` is
/// asked for a tiered cost, as for spree (702.172a), entwine (702.42a) and escalate (702.120a);
/// the chosen mode's cost joins the spell's total at 601.2f and its id is recorded once in the
/// paid marker. A total that cannot be paid returns the whole cast at payment (601.2h: “Unpayable
/// costs can't be paid”, 732.1). The card-text builder `choose_tiered` writes a mode as
/// `(cost, effect)`, the printed “[cost] — [effect]” line; it writes mana costs only, as every
/// printed tiered cost today is mana (the 7 cards Scryfall lists for the keyword, checked
/// 2026-12-22), while `AdditionalCost` already carries the non-mana `parts` half a future
/// non-mana mode cost would use. Tiered is spree (702.172a) with `ModeCount::one` instead of one
/// or more, so the charging arm for a chosen mode's own cost is the same one spree uses.
#[must_use]
pub fn tiered() -> logic::Keyword {
    logic::Keyword::from_plain(ID, Vec::new)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.183a/tiered");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = tiered();
        assert_eq!(keyword.id, terms::KeywordId("702.183a/tiered"));
        assert_eq!(keyword.abilities(), Vec::<terms::Modification>::new());
        let card = cards::instant("Thunder Magic", cost![R]).keyword(keyword);
        assert_eq!(
            card.additional_cast_costs(),
            Vec::<terms::AdditionalCost>::new()
        );
    }
}
