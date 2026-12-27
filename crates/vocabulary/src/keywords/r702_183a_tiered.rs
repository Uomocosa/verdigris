use crate::prelude::*;

/// 702.183a
///
/// Tiered is a static ability found on some modal spells (see rule 700.2) that applies while the
/// spell is on the stack. Tiered means “Choose one. As an additional cost to cast this spell, pay
/// the cost associated with that mode.”
///
/// # Notes
///
/// The cost is an ability of the spell
/// (`additional_cost(ID).may(costs_of_chosen_modes()).for_chosen_modes()`). `may` is the
/// builder every additional cost uses (entwine, 702.42a; escalate, 702.120a), not an
/// option: choosing the mode is itself the announcement (601.2b), so no `MAY` is asked,
/// and 702.183a says “pay the cost associated with that mode”, as 700.2h says each such
/// cost “must be paid as the spell is cast if that mode is chosen”. Each mode's own cost is
/// written before that mode in the spell's `terms::Modes::mode_costs` (700.2h: “Some modal
/// spells have one or more modes with a cost listed before the effect of that mode”), with
/// an empty keyword id: this keyword supplies the id and instance the paid marker records
/// when the chosen mode's cost joins the spell's total at 601.2f (`charged_mode_costs` in
/// `r601_2c_targets`). A total that cannot be paid returns the whole cast at payment
/// (601.2h: “Unpayable costs can't be paid”, 732.1). The card-text builder `choose_tiered`
/// writes a mode as `(cost, effect)`, the printed “[cost] — [effect]” line; it writes mana
/// costs only, as every printed tiered cost today is mana (the 7 cards Scryfall lists for the
/// keyword, checked 2026-12-22), while `AdditionalCost` already carries the non-mana `parts`
/// half a future non-mana mode cost would use. Tiered is spree (702.172a) with
/// `ModeCount::one` instead of one or more, so the charging arm for a chosen mode's own cost
/// is the same one spree uses.
///
/// “Choose one” is this keyword's too (`choose_mode_count(ModeCount::one())`, a
/// `Modification::ModeCount`): `choose_tiered` on the card writes no count, and casting
/// reads the count from whatever ability says it, never from this keyword's id, so a custom
/// card or keyword can say it as well. A spell with no such ability keeps the count its own
/// text prints (`choose_modes(modes, count)`).
#[keyword(ID)]
pub fn tiered() -> logic::Keyword {
    choose_mode_count(terms::ModeCount::one());
    additional_cost(ID).may(costs_of_chosen_modes()).for_chosen_modes()
}

pub const ID: terms::KeywordId = terms::KeywordId("702.183a/tiered");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = tiered();
        assert_eq!(keyword.id, terms::KeywordId("702.183a/tiered"));
        assert_eq!(keyword.abilities().len(), 2);
        assert_eq!(
            keyword.abilities()[0],
            terms::Modification::ModeCount(terms::ModeCount::one())
        );
        let card = cards::instant("Thunder Magic", cost![R]).keyword(keyword);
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
