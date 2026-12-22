use crate::prelude::*;

/// 702.172a
///
/// Spree is a static ability found on some modal spells (see rule 700.2) that applies while the
/// spell on the stack. Spree means “Choose one or more modes. As an additional cost to cast this
/// spell, pay the costs associated with those modes.”
///
/// # Notes
///
/// 702.172b Cards with the spree ability have a plus sign icon in the upper right corner of the
/// card, and use a plus sign (+) rather than traditional bullet points. These symbols are a
/// visual reminder that this card requires an additional cost to be cast, and do not have
/// additional rules meaning.
///
/// The keyword itself carries no cost data: each mode's own cost (700.2h: “Some modal spells have
/// one or more modes with a cost listed before the effect of that mode. This indicates that the
/// mode has an additional cost that must be paid as the spell is cast if that mode is chosen”)
/// is written before that mode in the spell's `terms::Modes::mode_costs`, as
/// `terms::AdditionalCost::for_chosen_mode` with this keyword's id, and “Choose one or more
/// modes” is the modes' `ModeCount::one_or_more`. Choosing a mode is itself the announcement
/// (601.2b), so no `MAY` is asked for a spree cost, as for entwine (702.42a) and escalate
/// (702.120a); the chosen modes' costs join the spell's total at 601.2f and their ids are
/// recorded once per chosen mode in the paid marker. A total that cannot be paid returns the
/// whole cast at payment (601.2h: “Unpayable costs can't be paid”, 732.1). The card-text builder
/// `choose_spree` writes a mode as `(cost, effect)`, the printed “+ [cost] — [effect]” line; it
/// writes mana costs only, as every printed spree cost today is mana (the 21 cards Scryfall lists
/// for the keyword, checked 2026-12-22), while `AdditionalCost` already carries the non-mana
/// `parts` half a future non-mana mode cost would use. Tiered (702.183a) is the same per-mode
/// cost with `ModeCount::one` instead of one or more, so it needs only its own marker keyword.
#[must_use]
pub fn spree() -> logic::Keyword {
    logic::Keyword::from_plain(ID, Vec::new)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.172a/spree");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = spree();
        assert_eq!(keyword.id, terms::KeywordId("702.172a/spree"));
        assert_eq!(keyword.abilities(), Vec::<terms::Modification>::new());
        let card = cards::instant("Explosive Derailment", cost![R]).keyword(keyword);
        assert_eq!(
            card.additional_cast_costs(),
            Vec::<terms::AdditionalCost>::new()
        );
    }
}
