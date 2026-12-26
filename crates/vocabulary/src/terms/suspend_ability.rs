use crate::logic;
use crate::terms;

/// 702.62a
///
/// Suspend is a keyword that represents three abilities. The first is a static ability that
/// functions while the card with suspend is in a player’s hand. The second and third are
/// triggered abilities that function in the exile zone. “Suspend N—[cost]” means “If you
/// could begin to cast this card by putting it onto the stack from your hand, you may pay
/// [cost] and exile it with N time counters on it. This action doesn’t use the stack,” and
/// “At the beginning of your upkeep, if this card is suspended, remove a time counter from
/// it,” and “When the last time counter is removed from this card, if it’s exiled, you may
/// play it without paying its mana cost if able. If you don’t, it remains exiled. If you
/// cast a creature spell this way, it gains haste until you lose control of the spell or
/// the permanent it becomes.”
///
/// # Notes
///
/// The suspend cost and the time-counter count are carried together as keyword data
/// (`terms::SuspendAbility`, read back by `CardDefinition::suspend_abilities`): the special
/// action (`r116_2f_suspend_special_action`) pays `suspend_cost` and exiles the card with
/// `amount` time counters. The cast when the last counter is removed is the alternative
/// cost carried here (mana {0}, from exile), announced by the trigger as an effect
/// (`cast_for`, the madness shape, 702.35a) rather than as a player-announced cast form, so
/// it is not listed by `alternative_cast_costs_from`: 702.62a’s cast happens only as the
/// last-counter trigger resolves, and 702.62d sends it through 601.2b and 601.2f–h like any
/// alternative cost. The haste is granted when a creature spell is cast this way
/// (`it.gain(haste()).until_you_lose_control()`), not a static ability like dash's
/// (702.109a).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SuspendAbility {
    /// The keyword granting this suspend ability (702.62a).
    pub id: terms::KeywordId,
    /// 702.62a: “exile it with N time counters on it”.
    pub amount: terms::KeywordAmount,
    /// 702.62a: “you may pay [cost] and exile it” (the special action, 116.2f).
    pub suspend_cost: logic::Cost,
    /// 702.62a: “you may play it without paying its mana cost” from exile.
    pub cast: terms::AlternativeCost,
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::SuspendAbility;

    #[test]
    fn test_usage() {
        let ability = SuspendAbility {
            id: terms::KeywordId("702.62a/suspend"),
            amount: terms::KeywordAmount(4),
            suspend_cost: cost![U],
            cast: terms::AlternativeCost::mana_only(
                terms::KeywordId("702.62a/suspend"),
                logic::Cost::default(),
                terms::ZoneName::Exile,
            ),
        };
        assert_eq!(ability.id, terms::KeywordId("702.62a/suspend"));
        assert_eq!(ability.amount, terms::KeywordAmount(4));
        assert_eq!(ability.suspend_cost, cost![U]);
        assert_eq!(ability.cast.from, terms::ZoneName::Exile);
        assert_eq!(ability.cast.mana, logic::Cost::default());
    }
}
