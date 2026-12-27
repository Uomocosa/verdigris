use crate::prelude::*;

/// 702.180a
///
/// Harmonize represents three static abilities: one that functions while the card is in a player’s
/// graveyard and two that function while the spell with harmonize is on the stack. “Harmonize
/// [cost]” means “You may cast this card from your graveyard by paying [cost] and tapping up to
/// one untapped creature you control rather than paying this spell’s mana cost,” “If you cast this
/// spell using its harmonize ability, its total cost is reduced by an amount of generic mana equal
/// to the tapped creature’s power,” and “If the harmonize cost was paid, exile this card instead of
/// putting it anywhere else any time it would leave the stack.” Casting a spell using its harmonize
/// ability follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.180b You choose which creature to tap as you choose to pay a spell’s harmonize cost (see
/// rule 601.2b), and then tap that creature as you pay the total cost.
///
/// # Notes
///
/// The cost is written on the permission (the escape shape, 702.138a):
/// `THIS.may_be_cast_from(GRAVEYARD).by((pay(mana) & tap(up_to(1, creature())))
/// .rather_than(MANA_COST))`:
/// the creature is chosen and tapped at 601.2e,
/// before the 601.2g mana window, and taking the chosen creature lowers the spell's generic mana
/// by its current power when the cost is taken at 601.2h. The third static ability is the
/// stack replacement written out in the keyword body (the flashback shape, 702.34a): if the
/// harmonize cost was paid, the spell is exiled instead of being put anywhere else when it
/// would leave the stack. A spell already going to exile is not replaced: exiling it instead
/// of exiling it is not a replacement, and the replacement enumeration in the engine skips it.
///
/// Legality turns on the announced form (601.3e): a `CastForm::Normal` cast from the
/// graveyard is refused in `r601_2a` (only the alternative cost allows casting from
/// there), while an announced `CastForm::Alternative(702.180a/harmonize, 0)` is recorded on the
/// spell and taken exactly in `r601_2c`, never re-asked (601.2b).
#[keyword("702.180a/harmonize")]
pub fn harmonize(mana: logic::Mana) -> logic::Keyword {
    THIS.may_be_cast_from(GRAVEYARD)
        .by((pay(mana) & tap(up_to(1, creature()))).rather_than(MANA_COST));
    // 702.180a: "If the harmonize cost was paid, exile this card instead of putting it anywhere
    // else any time it would leave the stack."
    if_(THIS).would(leave(STACK)).when(cost(ID).was_paid()).instead(exile(THIS))
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::creature;
    use crate::terms;

    use super::harmonize;

    #[test]
    fn test_usage() {
        let keyword = harmonize(cost![5, R, R]);
        assert_eq!(keyword.id, terms::KeywordId("702.180a/harmonize"));
        assert_eq!(
            keyword.alternative_cost(),
            Some(terms::ActionCost {
                form: terms::CastFormKind::Alternative,
                id: terms::KeywordId("702.180a/harmonize"),
                instance: 0,
                pay: crate::logic::Cost {
                    mana: cost![5, R, R],
                    parts: vec![terms::CostPart::Tap {
                        count: 1,
                        minimum: 0,
                        filter: creature(),
                    }],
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
        assert_eq!(keyword.abilities().len(), 2);
    }
}
