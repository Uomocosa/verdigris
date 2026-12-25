use crate::events;
use crate::prelude::*;

/// 702.187a Mayhem is a static ability that functions while the card with mayhem is in a player’s
/// graveyard.
///
/// 702.187b “Mayhem [cost]” means “As long as you discarded this card this turn, you may cast it
/// from your graveyard by paying [cost] rather than paying its mana cost.” Casting a spell using
/// its mayhem ability follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.187c “Mayhem” without a cost means “You may play this card from your graveyard if you
/// discarded it this turn.”
///
/// # Notes
///
/// The graveyard permission is `THIS.may_be_cast_from(GRAVEYARD)` while the spell is in its
/// caster's graveyard and this card was discarded this turn (the escape shape, 702.138a). The
/// cost is an ability of the spell (`YOU.may(pay(mana)).rather_than(MANA_COST)
/// .from(terms::ZoneName::Graveyard)`, from the graveyard); its `.if_(discarded_this_turn())`
/// condition must hold for the cost to be offered at all, and says this card was discarded this
/// turn: a `Discard` event in this turn's history (`happened(DISCARD).at(CARDS).this_turn()`)
/// whose discarded cards include the spell being cast (`events::Cast::SPELL`). “You may cast” is
/// the caster's yes/no pick while casting, asked by `r601_2c_targets`.
///
/// Deviation: 702.187c (““Mayhem” without a cost means “You may play this card from your
/// graveyard if you discarded it this turn.””) is not modelled: no no-cost mayhem card is a
/// fixture yet, and playing a land from the graveyard needs its own permission.
///
/// Legality turns on the announced form (601.3e): a `CastForm::Normal` cast from the
/// graveyard is refused in `r601_2a` (only the alternative cost allows casting from
/// there), while an announced `CastForm::Alternative(702.187a/mayhem, 0)` is recorded on the spell
/// and taken exactly in `r601_2c`, never re-asked (601.2b).
#[keyword("702.187a/mayhem")]
pub fn mayhem(mana: logic::Cost) -> logic::Keyword {
    THIS.may_be_cast_from(GRAVEYARD).if_(discarded_this_turn());
    YOU.may(pay(mana))
        .rather_than(MANA_COST)
        .from(terms::ZoneName::Graveyard)
        .if_(discarded_this_turn())
}

/// "you discarded this card this turn" (702.187b), asked of the casting event: a `Discard` in
/// this turn's history (701.9a) whose `CARDS` include the spell (`events::Cast::SPELL`).
fn discarded_this_turn() -> logic::Condition {
    happened(DISCARD).at(events::Discard::CARDS).this_turn().of(events::Cast::SPELL)
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::mayhem;

    #[test]
    fn test_usage() {
        let keyword = mayhem(cost![1, R]);
        assert_eq!(keyword.id, terms::KeywordId("702.187a/mayhem"));
        let alternative = keyword.alternative_cost().unwrap();
        assert_eq!(alternative.mana, cost![1, R]);
        assert_eq!(alternative.from, terms::ZoneName::Graveyard);
        assert!(alternative.condition.is_some());
        assert_eq!(alternative.parts, Vec::<terms::CastCostPart>::new());
    }
}
