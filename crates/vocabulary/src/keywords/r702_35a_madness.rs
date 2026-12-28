use crate::prelude::*;

/// 702.35a
///
/// Madness is a keyword that represents two abilities. The first is a static ability that
/// functions while the card with madness is in a player’s hand. The second is a triggered
/// ability that functions when the first ability is applied. “Madness [cost]” means “If a
/// player would discard this card, that player discards it, but exiles it instead of putting
/// it into their graveyard” and “When this card is exiled this way, its owner may cast it by
/// paying [cost] rather than paying its mana cost. If that player doesn’t, they put this card
/// into their graveyard.”
///
/// # See also
///
/// 702.35b Casting a spell using its madness ability follows the rules for paying alternative
/// costs in rules 601.2b and 601.2f–h.
///
/// 702.35c After resolving a madness triggered ability, if the exiled card wasn’t cast and was
/// moved to a public zone, effects referencing the discarded card can find that card. See
/// rule 400.7k.
///
/// # Notes
///
/// The “may cast it” is asked as the triggered ability resolves (608.2g): accepting proposes
/// the cast for the madness cost, declining puts the card into its owner's graveyard. The
/// trigger hangs off the replacement with `.when_you_do(..)`: the replacement opens a linked
/// pair (607.2b), and the builder adds the `this_way()` condition itself, so only a card this
/// replacement exiled triggers, not one another exile (for example Journey to Nowhere) put
/// into exile. The replacement's discard test is `PUT_INTO_GRAVEYARD & BY_DISCARD` (701.9a:
/// “To discard a card, move it from its owner’s hand to that player’s graveyard”): a discard
/// is always hand to graveyard, so no from-hand conjunct is written. The `.otherwise` effect
/// rides on the cast's cost, so it also runs when a cast that started is undone (732.1).
///
/// 702.35c is not implemented: “After resolving a madness triggered ability, if the exiled card
/// wasn’t cast and was moved to a public zone, effects referencing the discarded card can find
/// that card. See rule 400.7k.” Only the trigger’s own moved object finds the card while it
/// resolves; an effect referencing the discarded card after the trigger has resolved cannot
/// find it.
#[keyword("702.35a/madness")]
pub fn madness(cost: logic::Mana) -> logic::Keyword {
    if_(THIS)
        .would(PUT_INTO_GRAVEYARD & BY_DISCARD)
        .instead(exile(THIS))
        .functions_in(HAND)
        .when_you_do(|it| YOU.may(it.cast_for(cost)).otherwise(put(it).into(GRAVEYARD.of(OWNER))))
}
