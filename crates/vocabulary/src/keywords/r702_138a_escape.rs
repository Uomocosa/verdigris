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
/// Like flashback (702.34a), the cost is written on the permission:
/// `THIS.may_be_cast_from(GRAVEYARD).by((pay(mana) & exile(..)).rather_than(MANA_COST))` —
/// escape has no instant-or-sorcery limit: it appears on permanents too. Its mana part locks in at
/// 601.2f and its non-mana parts (702.138a "Exile eight other cards from your graveyard") are
/// chosen and paid at 601.2h. Casting with escape follows the rules for paying alternative costs in
/// rules 601.2b and 601.2f–h.
///
/// Unlike flashback there is no second stack ability: nothing replaces the spell leaving the
/// stack, it stays on the stack (702.138d) and enters as a new object (400.7a).
///
/// Legality turns on the announced form (601.3e): a `CastForm::Normal` cast from the
/// graveyard is refused in `r601_2a` (only the alternative cost allows casting from
/// there), while an announced `CastForm::Alternative(702.138a/escape, 0)` is recorded on the spell
/// and taken exactly in `r601_2c`, never re-asked (601.2b).
#[keyword("702.138a/escape")]
pub fn escape(cost: logic::CostOrEffect) -> logic::Keyword {
    THIS.may_be_cast_from(GRAVEYARD).by(cost.rather_than(MANA_COST))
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
    enters_with(amount).if_(cost(ID).was_paid())
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::YOU;
    use crate::card_text::{exile, pay};
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::escape;

    #[test]
    fn test_usage() {
        let keyword = escape(
            pay(cost![R, R])
                & exile(terms::Amount::Fixed(8) * logic::Filter::from_in_zone(GRAVEYARD.of(YOU))),
        );
        assert_eq!(keyword.id, terms::KeywordId("702.138a/escape"));
        assert_eq!(
            keyword.alternative_cost(),
            Some(terms::ActionCost {
                form: terms::CastFormKind::Alternative,
                id: terms::KeywordId("702.138a/escape"),
                instance: 0,
                pay: logic::Cost {
                    mana: cost![R, R],
                    parts: vec![terms::CostPart::exile_from_graveyard(8)],
                },
                condition: None,
                from: Some(terms::ZoneName::Graveyard),
                listed: None,
                turn_up_cost: None,
                target: None,
                to_graveyard_if_not_cast: false,
                rather_than: Some(terms::MANA_COST),
                when: terms::AdditionalCostWhen::Announced,
                repeatable: false,
            })
        );
    }
}
