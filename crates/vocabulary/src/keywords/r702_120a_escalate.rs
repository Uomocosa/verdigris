use crate::prelude::*;

/// 702.120a
///
/// Escalate is a static ability of modal spells (see rule 700.2) that functions while the spell
/// with escalate is on the stack. “Escalate [cost]” means “For each mode you choose beyond the
/// first as you cast this spell, you pay an additional [cost].” Paying a spell’s escalate cost
/// follows the rules for paying additional costs in rules 601.2f–h.
///
/// # Notes
///
/// Spree (702.172a) charges each mode's own cost instead, from `Modes::mode_costs` with
/// `AdditionalCostWhen::ForChosenMode`, in the same place (`charged_mode_costs`).
///
/// The cost is carried as keyword data (`terms::AdditionalCost::for_each_mode_beyond_first`):
/// the number of modes chosen beyond the first decides how many times it is paid, with no
/// question of its own and no affordability check of its own, as for entwine (702.42a) and
/// kicker (702.33a). Each payment joins the spell's total at 601.2f, its mana adding and its
/// non-mana parts repeating, and the paid marker records the keyword's id once per payment;
/// a total that cannot be paid returns the whole cast at payment (601.2h: “Unpayable costs
/// can't be paid”, 732.1). The cost is a mana cost plus non-mana parts, as escape passes its
/// parts (702.138a): an escalate cost that is a discard or a tap is the `parts` half, paid at
/// 601.2h like bargain's (702.166a), once per mode beyond the first. No card in the pool
/// has a non-mana escalate cost yet: the two that do (Collective Effort, “Tap an untapped
/// creature you control”, and Collective Brutality, “Discard a card”) each have a mode with
/// no syntax today — Effort's third mode (“each creature target player controls”: `controlled_by`
/// takes only the relative `Players`, never a chosen target) and Brutality's first (reveal a
/// hand and choose a card from it). Their parts repeat through the same charging as mana
/// below, so either fits once its modes can be written.
#[must_use]
pub fn escalate(mana: logic::Cost, parts: Vec<terms::CastCostPart>) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::for_each_mode_beyond_first(ID, mana, parts),
        |_additional_cost| Vec::new(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.120a/escalate");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = escalate(cost![3], Vec::new());
        assert_eq!(keyword.id, terms::KeywordId("702.120a/escalate"));
        assert_eq!(keyword.abilities(), Vec::<terms::Modification>::new());
        let card = cards::instant("Borrowed Hostility", cost![R]).keyword(keyword);
        assert_eq!(
            card.additional_cast_costs(),
            vec![terms::AdditionalCost::for_each_mode_beyond_first(
                ID,
                cost![3],
                Vec::new()
            )]
        );
    }
}
