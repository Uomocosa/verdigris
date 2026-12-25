use crate::prelude::*;

/// 702.33a
///
/// Kicker is a static ability that functions while the spell with kicker is on the stack.
/// “Kicker [cost]” means “You may pay an additional [cost] as you cast this spell.” Paying a
/// spell’s kicker cost(s) follows the rules for paying additional costs in rules 601.2b and
/// 601.2f–h.
///
/// # Restates
///
/// 702.33b The phrase “Kicker [cost 1] and/or [cost 2]” means the same thing as “Kicker [cost 1],
/// kicker [cost 2].”
///
/// # See also
///
/// 702.33d If a spell’s controller declares the intention to pay any of that spell’s kicker costs,
/// that spell has been “kicked.” If a spell has two kicker costs or has multikicker, it may be
/// kicked multiple times. See rule 601.2b.
///
/// 702.33e Objects with kicker or multikicker have additional abilities that specify what happens
/// if they were kicked. These abilities are linked to the kicker or multikicker abilities printed
/// on that object: they can refer only to those specific kicker or multikicker abilities. See rule
/// 607, “Linked Abilities.”
///
/// 702.33f Objects with more than one kicker cost may also have abilities that each correspond to a
/// specific kicker cost. Those abilities contain the phrases “if it was kicked with its [A] kicker”
/// and “if it was kicked with its [B] kicker,” where A and B are the first and second kicker costs
/// listed on the card, respectively. Each of those abilities is linked to the appropriate kicker
/// ability.
///
/// 702.33g If part of a spell’s ability has its effect only if that spell was kicked, and that part
/// of the ability includes any targets, the spell’s controller chooses those targets only if that
/// spell was kicked. Otherwise, the spell is cast as if it did not have those targets. See rule
/// 601.2c.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AdditionalCost`): its mana part is added to
/// the total cost locked in at 601.2f, and whether it was paid is read back from the spell's
/// paid marker through `cost(ID)` (702.33d) — see `was_kicked` below, the builder a card's own
/// “if this spell was kicked” ability uses. It reads every kicker instance (702.33d: “any of
/// that spell’s kicker costs”), so a spell kicked with only its second kicker cost still
/// reads kicked. Two deviations: “if it was kicked with its [A] kicker” / “[B] kicker”
/// (702.33f, under `# See also` below) cannot yet tell the first kicker cost from the second
/// — no syntax names one kicker instance in spell text and no test card has that phrasing;
/// and kicked-only targets (702.33g) are not modelled — a kicked conditional
/// part's targets are still the spell's single target, chosen whether or not it was kicked.
#[must_use]
pub fn kicker(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::optional(ID, mana),
        |_additional_cost| Vec::new(),
    )
}

pub(crate) const ID: terms::KeywordId = terms::KeywordId("702.33a/kicker");

/// “If this spell was kicked” (702.33d: “declares the intention to pay any of that
/// spell’s kicker costs”), read off this spell's paid marker across every kicker
/// instance it has.
#[must_use]
pub fn was_kicked() -> logic::Condition {
    cost(ID).any_instance().was_paid()
}

/// “For each time it was kicked” (702.33d: “it may be kicked multiple times”), read
/// off this object's paid marker across every kicker instance it has.
#[must_use]
pub fn times_kicked() -> terms::Amount {
    cost(ID).any_instance().times_paid()
}
