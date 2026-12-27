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
/// The cost is an ability of the spell
/// (`additional_cost(ID).may(costs_of_chosen_modes()).for_chosen_modes()`). `may` is the
/// builder every additional cost uses (entwine, 702.42a; escalate, 702.120a), not an
/// option: choosing a mode is itself the announcement (601.2b), so no `MAY` is asked, and
/// 702.172a says “pay the costs associated with those modes”, as 700.2h says each such cost
/// “must be paid as the spell is cast if that mode is chosen”. Each mode's own cost is
/// written before that mode in the spell's `terms::Modes::mode_costs` (700.2h: “Some modal
/// spells have one or more modes with a cost listed before the effect of that mode”), with
/// an empty keyword id: this keyword supplies the id and instance the paid marker records,
/// once per chosen mode, when the costs join the spell's total at 601.2f (`charged_mode_costs`
/// in `r601_2c_targets`). A total that cannot be paid returns the whole cast at payment
/// (601.2h: “Unpayable costs can't be paid”, 732.1). The card-text builder `choose_spree`
/// writes a mode as `(cost, effect)`, the printed “+ [cost] — [effect]” line; it writes mana
/// costs only, as every printed spree cost today is mana (the 21 cards Scryfall lists for the
/// keyword, checked 2026-12-22), while `AdditionalCost` already carries the non-mana `parts`
/// half a future non-mana mode cost would use. Tiered (702.183a) is the same per-mode cost
/// with `ModeCount::one` instead of one or more, under its own keyword.
///
/// “Choose one or more modes” is this keyword's too
/// (`choose_mode_count(ModeCount::one_or_more())`, a `Modification::ModeCount`):
/// `choose_spree` on the card writes no count, and casting reads the count from whatever
/// ability says it, never from this keyword's id, so a custom card or keyword can say it
/// as well. A spell with no such ability keeps the count its own text prints
/// (`choose_modes(modes, count)`).
#[keyword(ID)]
pub fn spree() -> logic::Keyword {
    choose_mode_count(terms::ModeCount::one_or_more());
    additional_cost(ID).may(costs_of_chosen_modes()).for_chosen_modes()
}

pub const ID: terms::KeywordId = terms::KeywordId("702.172a/spree");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = spree();
        assert_eq!(keyword.id, terms::KeywordId("702.172a/spree"));
        assert_eq!(keyword.abilities().len(), 2);
        assert_eq!(
            keyword.abilities()[0],
            terms::Modification::ModeCount(terms::ModeCount::one_or_more())
        );
        let card = cards::instant("Explosive Derailment", cost![R]).keyword(keyword);
        assert_eq!(
            card.additional_cast_costs(),
            vec![terms::AdditionalCost::for_chosen_mode(
                ID,
                logic::Cost::default(),
                Vec::new()
            )]
        );
    }
}
