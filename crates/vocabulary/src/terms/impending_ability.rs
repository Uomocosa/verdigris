use crate::terms;

/// 702.176a
///
/// Impending is a keyword that represents four abilities. The first is a static ability
/// that functions while the spell with impending is on the stack. The second is static
/// ability that creates a replacement effect that may apply to the permanent with
/// impending as it enters the battlefield from the stack. The third is a static ability
/// that functions on the battlefield. The fourth is a triggered ability that functions on
/// the battlefield. “Impending N—[cost]” means “You may choose to pay [cost] rather than
/// pay this spell’s mana cost,” “If you chose to pay this permanent’s impending cost, it
/// enters with N time counters on it,” “As long as this permanent’s impending cost was
/// paid and it has a time counter on it, it’s not a creature,” and “At the beginning of
/// your end step, if this permanent’s impending cost was paid and it has a time counter
/// on it, remove a time counter from it.” Casting a spell for its impending cost follows
/// the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// The impending cost and the time-counter count are carried together as keyword data
/// (`terms::ImpendingAbility`, read back by `alternative_cast_costs_from`): its mana part
/// locks in at 601.2f like any mana cost. “You may pay” is the caster's yes/no pick while
/// casting, asked by `r601_2c_targets`. The enters-with replacement applies only when the
/// cost was paid, read back from `CastWithAlternativeCost` via `PaidAlternativeCost` (the
/// escape shape, 702.138a). “It’s not a creature” is a layer-4 type-changing static
/// (`Layered::LoseTypes`, 613.1d) that applies as long as the cost was paid and a time
/// counter remains, on the bare source filter (the living-metal shape, 702.161a): the
/// `creature()` filter of `this()` would stop matching once the type is lost. The end-step
/// removal is an intervening-if (603.4) trigger.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImpendingAbility {
    /// The keyword granting this impending ability (702.176a).
    pub id: terms::KeywordId,
    /// 702.176a: “it enters with N time counters on it”.
    pub amount: terms::KeywordAmount,
    /// 702.176a: “You may choose to pay [cost] rather than pay this spell’s mana cost”.
    pub cast: terms::AlternativeCost,
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::ImpendingAbility;

    #[test]
    fn test_usage() {
        let ability = ImpendingAbility {
            id: terms::KeywordId("702.176a/impending"),
            amount: terms::KeywordAmount(4),
            cast: terms::AlternativeCost::mana_only(
                terms::KeywordId("702.176a/impending"),
                cost![2, R, R],
                terms::ZoneName::Hand,
            ),
        };
        assert_eq!(ability.id, terms::KeywordId("702.176a/impending"));
        assert_eq!(ability.amount, terms::KeywordAmount(4));
        assert_eq!(ability.cast.from, terms::ZoneName::Hand);
        assert_eq!(ability.cast.mana, cost![2, R, R]);
        let _ = logic::Cost::default();
    }
}
