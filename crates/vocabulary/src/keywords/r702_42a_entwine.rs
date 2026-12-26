use crate::prelude::*;

/// 702.42a
///
/// Entwine is a static ability of modal spells (see rule 700.2) that functions while the spell is
/// on the stack. “Entwine [cost]” means “You may choose all modes of this spell instead of just
/// the number specified. If you do, you pay an additional [cost].” Using the entwine ability
/// follows the rules for choosing modes and paying additional costs in rules 601.2b and
/// 601.2f–h.
///
/// # See also
///
/// 702.42b If the entwine cost was paid, follow the text of each of the modes in the order
/// written on the card when the spell resolves.
///
/// # Notes
///
/// The cost is an ability of the spell
/// (`additional_cost(ID).may(cost).to_choose_all_modes()`): choosing all modes is itself
/// the announcement (601.2b), so no `MAY` is asked for it, and the cost joins the spell's
/// total at 601.2f and its paid marker like any additional cost (118.8), read back by
/// `was_entwined` below. The cost is written with the card's own verbs, as escape's is
/// (702.138a): an entwine cost that is a sacrifice is paid at 601.2h like bargain's
/// (702.166a). Whether all modes may be chosen is judged when the modes
/// are asked, as for every modal spell: each mode must be legal (700.2a), with no affordability
/// check of its own, as kicker has none. The announcement (601.2b) precedes the chance to
/// activate mana abilities (601.2g), and a total that cannot be paid returns the whole cast at
/// payment (601.2h, 732.1), mana and non-mana parts alike. If the printed mode count already allows
/// every mode, choosing all modes is not “instead of just the number specified”, so no entwine
/// cost is charged. Escalate (702.120a) is the same ability with
/// `AdditionalCostWhen::ForEachModeBeyondFirst`, charged once per mode beyond the first.
/// Spree (702.172a) charges each mode's own cost instead, from `Modes::mode_costs` with
/// `AdditionalCostWhen::ForChosenMode`.
#[keyword(ID)]
pub fn entwine(cost: logic::CostOrEffect) -> logic::Keyword {
    additional_cost(ID).may(cost).to_choose_all_modes()
}

const ID: terms::KeywordId = terms::KeywordId("702.42a/entwine");

/// “If the entwine cost was paid” (702.42b), read off this spell's paid marker.
#[must_use]
pub fn was_entwined() -> logic::Condition {
    cost(ID).was_paid()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = entwine(pay(cost![2]));
        assert_eq!(keyword.id, terms::KeywordId("702.42a/entwine"));
        assert_eq!(keyword.abilities().len(), 1);
        let card = cards::instant("Barbed Lightning", cost![2, R]).keyword(keyword);
        assert_eq!(
            card.additional_cast_costs(),
            vec![terms::AdditionalCost::to_choose_all_modes(
                ID,
                cost![2],
                Vec::new()
            )]
        );
        assert_eq!(was_entwined(), cost(ID).was_paid());
    }
}
