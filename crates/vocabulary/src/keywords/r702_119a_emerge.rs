use crate::prelude::*;

/// 702.119a
///
/// Emerge represents two static abilities that function while the spell with emerge is on the
/// stack. “Emerge [cost]” means “You may cast this spell by paying [cost] and sacrificing a
/// creature rather than paying its mana cost” and “If you chose to pay this spell’s emerge cost,
/// its total cost is reduced by an amount of generic mana equal to the sacrificed creature’s mana
/// value.” Casting a spell using its emerge ability follows the rules for paying alternative
/// costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.119b Emerge from [quality] is a variant of emerge. “Emerge from [quality] [cost]” means
/// “You may cast this spell by paying [cost] and sacrificing a [quality] permanent rather than
/// paying its mana cost” and “If you pay this spell’s emerge cost, its total cost is reduced by an
/// amount of generic mana equal to the sacrificed permanent’s mana value.”
///
/// 702.119c You choose which permanent to sacrifice as you choose to pay a spell’s emerge cost
/// (see rule 601.2b), and you sacrifice that permanent as you pay the total cost (see rule
/// 601.2h).
///
/// # Notes
///
/// The cost is an ability of the spell (`Modification::Cost` from the hand) with one
/// `CostPart::Sacrifice` part: the permanent is chosen at 601.2e and sacrificed at 601.2h as
/// a `Sacrifice` attempt (701.21a), so it cannot be responded to. Because it is an ability, the
/// casting rules read it as layered (613.1f), so a granted emerge is offered like a printed one.
/// The reduction is written in this keyword (`THIS.costs_less(paid_with(ID).mana_value())`):
/// when the sacrifice answer is taken (`r601_2h_pay`) the engine reads it back, resolves
/// `paid_with(ID)` to the sacrificed permanent and lowers the spell's generic mana
/// by its mana value (202.3). A token that copies a card acquires the copied mana cost (707.2), so
/// sacrificing it reduces by the copied card's mana value; that case is recorded as a known bug in
/// `r601_2h_pay` (the token's definition cost is read as {0} there). No card here reads “was
/// cast with emerge” back, so no such builder is offered yet.
#[keyword("702.119a/emerge")]
pub fn emerge(cost: logic::Mana) -> logic::Keyword {
    emerge_cost(creature(), cost);
    THIS.costs_less(paid_with(ID).mana_value())
}

fn emerge_cost(quality: logic::Filter, cost: logic::Mana) -> logic::RatherThan {
    YOU.may(pay(cost) & sacrifice(one(quality))).rather_than(MANA_COST)
}

const EMERGE_FROM_ID: terms::KeywordId = terms::KeywordId("702.119b/emerge-from");

/// 702.119b Emerge from [quality] is a variant of emerge. “Emerge from [quality] [cost]” means
/// “You may cast this spell by paying [cost] and sacrificing a [quality] permanent rather than
/// paying its mana cost” and “If you pay this spell’s emerge cost, its total cost is reduced by an
/// amount of generic mana equal to the sacrificed permanent’s mana value.”
#[keyword(EMERGE_FROM_ID)]
pub fn emerge_from(quality: logic::Filter, cost: logic::Mana) -> logic::Keyword {
    emerge_cost(quality, cost);
    THIS.costs_less(paid_with(EMERGE_FROM_ID).mana_value())
}
