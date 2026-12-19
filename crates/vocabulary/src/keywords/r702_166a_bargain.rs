use crate::prelude::*;

/// 702.166a
///
/// Bargain is a static ability that functions while the spell with bargain is on the stack.
/// “Bargain” means “As an additional cost to cast this spell, you may sacrifice an artifact,
/// enchantment, or token.” Paying a spell’s bargain cost follows the rules for paying
/// additional costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.166b If a spell’s controller declares the intention to pay that spell’s bargain cost,
/// that spell has been “bargained.” See rule 601.2b.
///
/// 702.166c Objects with bargain have additional abilities that specify what happens if they
/// were bargained. These abilities are linked to the bargain ability printed on that object:
/// they can refer only to that specific bargain ability. See rule 607, “Linked Abilities.”
///
/// 702.166d If part of a spell’s ability has its effect only if that spell was bargained and
/// that part of the ability includes any targets, the spell’s controller chooses those targets
/// only if that spell was bargained. Otherwise, the spell is cast as if it did not have those
/// targets. See rule 601.2c.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AdditionalCost::sacrifice`): one
/// `CastCostPart::Sacrifice` part, chosen at 601.2e and paid at 601.2h as a `Sacrifice`
/// attempt (701.21a), so it cannot be responded to and any “dies” triggers wait for the spell
/// to become cast (601.2i). Whether it was bargained is read back from the spell's paid
/// marker by `was_bargained` below (702.166b), the builder a card's own “if this spell was
/// bargained” ability uses; that marker is this bargain ability's alone, which is the link
/// 702.166c asks for. A bargained-only part's targets are written `only_if(was_bargained())`
/// on the card: the 601.2b announcement is known when targets are chosen at 601.2c, through
/// the shared `PaidAdditionalCost` requirement (the awaken shape, 702.113b).
#[must_use]
pub fn bargain() -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::sacrifice(ID, artifact() | enchantment() | token()),
        |_additional_cost| Vec::new(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.166a/bargain");

/// “If this spell was bargained” (702.166b), read off this spell's paid marker.
#[must_use]
pub fn was_bargained() -> logic::Condition {
    logic::Condition::PaidAdditionalCost(ID).of(THIS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = bargain();
        assert_eq!(keyword.id, terms::KeywordId("702.166a/bargain"));
        assert_eq!(keyword.abilities(), Vec::<terms::Modification>::new());
        let card = cards::instant("Candy Grapple", cost![1, B]).keyword(keyword);
        assert_eq!(
            card.additional_cast_costs(),
            vec![terms::AdditionalCost::sacrifice(
                ID,
                artifact() | enchantment() | token()
            )]
        );
        assert_eq!(
            was_bargained(),
            logic::Condition::PaidAdditionalCost(ID).of(THIS)
        );
    }
}
