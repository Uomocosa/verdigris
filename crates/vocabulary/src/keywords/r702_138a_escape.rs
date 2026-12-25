use crate::events;
use crate::prelude::*;

/// 702.138a
///
/// Escape represents a static ability that functions while the card with escape is in a player’s
/// graveyard. “Escape [cost]” means “You may cast this card from your graveyard by paying [cost]
/// rather than paying its mana cost.” Casting a spell using its escape ability follows the rules
/// for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// Like flashback (702.34a), the permission is `THIS.may_be_cast_from(GRAVEYARD)` while the
/// spell is in its caster's graveyard, with no instant-or-sorcery limit: escape appears on
/// permanents too. The cost is an ability of the spell (`YOU.may(pay(mana))
/// .rather_than(MANA_COST).from(terms::ZoneName::Graveyard)`, with the card's `parts` added by
/// `.with(..)`): its mana part locks in at 601.2f and its non-mana parts (702.138a "Exile eight
/// other cards from your graveyard") are chosen and paid at 601.2h. Casting with escape follows
/// the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// Unlike flashback there is no second stack ability: nothing replaces the spell leaving the
/// stack, it stays on the stack (702.138d) and enters as a new object (400.7a).
///
/// Legality turns on the announced form (601.3e): a `CastForm::Normal` cast from the
/// graveyard is refused in `r601_2a` (only the alternative cost allows casting from
/// there), while an announced `CastForm::Alternative(702.138a/escape, 0)` is recorded on the spell
/// and taken exactly in `r601_2c`, never re-asked (601.2b).
#[keyword("702.138a/escape")]
pub fn escape(mana: logic::Cost, parts: Vec<terms::CastCostPart>) -> logic::Keyword {
    THIS.may_be_cast_from(GRAVEYARD);
    let alternative = {
        let mut alternative =
            YOU.may(pay(mana)).rather_than(MANA_COST).from(terms::ZoneName::Graveyard);
        for part in parts {
            alternative = alternative.with(part);
        }
        alternative
    };
    alternative
}

/// 702.138c
///
/// An ability that reads “[This permanent] escapes with [one or more of a kind of counter]” means
/// “If this permanent escaped, it enters with [those counters]” That ability may have a triggered
/// ability linked to it that triggers “When it enters this way.” (See rule 603.11.) Such a
/// triggered ability triggers when that permanent enters the battlefield after its replacement
/// effect was applied, even if that replacement effect had no effect.
///
/// # Notes
///
/// The builder for a card's own "escapes with [amount]" ability (Ox of Agonas): an enters-with
/// replacement that applies only when this permanent's spell was cast with escape, read back from
/// `CastWithAlternativeCost` via `PaidAlternativeCost`.
#[must_use]
pub fn escapes_with(amount: terms::CounterAmount) -> terms::Replacement {
    enters_with(amount).if_(cost(ID).of(events::MoveToZone::OBJECT).was_paid())
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::escape;

    #[test]
    fn test_usage() {
        let keyword = escape(
            cost![R, R],
            vec![terms::CastCostPart::exile_from_graveyard(8)],
        );
        assert_eq!(keyword.id, terms::KeywordId("702.138a/escape"));
        assert_eq!(
            keyword.alternative_cost(),
            Some(terms::AlternativeCost {
                id: terms::KeywordId("702.138a/escape"),
                instance: 0,
                mana: cost![R, R],
                parts: vec![terms::CastCostPart::exile_from_graveyard(8)],
                condition: None,
                from: terms::ZoneName::Graveyard,
                to_graveyard_if_not_cast: false,
            })
        );
    }
}
