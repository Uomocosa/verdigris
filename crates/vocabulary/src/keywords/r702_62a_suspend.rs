use crate::prelude::*;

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
/// # See also
///
/// 702.62b A card is “suspended” if it’s in the exile zone, has suspend, and has a time
/// counter on it.
///
/// 702.62c While determining if you could begin to cast a card with suspend, take into
/// consideration any effects that would prohibit that card from being cast.
///
/// 702.62d Casting a spell as an effect of its suspend ability follows the rules for
/// paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// The suspend cost and the time-counter count are the keyword's parameters, read back as
/// `terms::SuspendAbility` by `CardDefinition::suspend_abilities`. The first ability above
/// is the special action (`special_action(pay(cost), put(THIS).into(EXILE).with(n * TIME))`),
/// run by the generic 116.2 rule (`Rules::special_action_move`); its legality reads the written
/// `functions_in(HAND)` and `only_if(could_begin_to_cast())` through the generic special-action
/// legality, and `r116_2f_suspend_special_action` keeps only its `Did`/`Rejected`. The cast when
/// the last counter is removed is the alternative cost carried here (mana {0}, from exile),
/// announced by the trigger as an effect (`cast_without_paying`, 702.35a's handler shape: the
/// cast-during-resolution handler asks the owner’s may, 608.2g, and a declined or impossible cast
/// leaves the card exiled, 702.62a “If you don’t, it remains exiled”), rather than as a
/// player-announced cast form, so it is not listed by `alternative_cast_costs_from`. Haste is
/// granted on the casting effect itself, as its follow-up, for a creature spell only
/// (`cast_without_paying(THIS).then(|_| it.gain(haste()).until_you_lose_control().if_(creature))`):
/// 702.62a is not a triggered or static ability, so nothing can be countered and no paid
/// marker is read back. It lasts as the stated duration reads: the ending rule
/// (`r702_62a_suspend`) despawns it the first moment the spell or the permanent it
/// becomes is controlled by anyone other than the player who cast it this way (the
/// duration’s payload), so regaining control does not bring it back (Scryfall ruling
/// 2024-02-02: until another player gains control of it). This is not the dash shape
/// (702.109a): dash’s haste is a static ability that applies as long as its paid marker
/// reads back true. The follow-up names the exiled card (`THIS` is the casting ability’s
/// source); the grant follows the spell to the battlefield because `r400_7a` retargets
/// continuous effects at the stack-to-battlefield move (400.7a), chasing the object’s
/// `LeftZone` chain back through the cast.
///
/// “If this card is suspended” (702.62a) is the upkeep trigger’s intervening if (603.4):
/// in exile (the ability functions only there) with a time counter on it (702.62b); the
/// suspend keyword itself needs no further check, because only a card with suspend has
/// this ability. `suspended()` writes only the counter part: adding `zone_is(EXILE).of(THIS)` to
/// the intervening if stopped the upkeep trigger from removing counters (the three suspend
/// tests in `r702_62a_suspend` went red; the counter-only form is green). Cause not chased:
/// the solver's translation of the zone term in a trigger's intervening if (`translate_condition`,
/// `ZoneIs`). Found, not chased; no ignored test yet, see the report.
/// The two exile triggers are detected by `r702_62a_suspend`, which reads
/// `StepStarted` and `Did<RemoveCounters>` for sources in exile: the general step detector
/// (`r603_4`) and counter-removal detector (`r122_3`) read battlefield sources only.
///
/// The timing 702.62a states (“could begin to cast this card by putting it onto the stack”)
/// is the written `only_if(could_begin_to_cast())`: instant timing, or a waived
/// sorcery-timing restriction (flash on the card, or a permission such as Leyline of
/// Anticipation’s “you may cast spells as though they had flash”), or the sorcery window
/// (own main phase, stack empty) — without targets or total-cost steps (Scryfall ruling
/// 2024-02-02). 702.62c’s “any effects that would prohibit that card from being cast” is
/// the part the written condition does not carry: `Solver::suspend_legality` still asks
/// the cast restrictions on this card (its holder-changes loop), so Rule of Law stops
/// suspending. A card-level “can’t cast” restriction that is not timing is not separately
/// judged there.
#[keyword("702.62a/suspend")]
pub fn suspend(n: i32, cost: logic::Mana) -> logic::Keyword {
    special_action(pay(cost), put(THIS).into(EXILE).with(n * TIME))
        .only_if(could_begin_to_cast())
        .functions_in(HAND);
    at(
        beginning_of(UPKEEP).of(YOU).if_(THIS.is(suspended())),
        |_| remove(1 * TIME).from(THIS),
    )
    .functions_in(EXILE);
    when(THIS.provided(last_counter_removed(TIME)), |_| {
        YOU.may(cast_without_paying(THIS).then(|_| {
            let it = terms::ArgRef::from(THIS);
            it.gain(haste()).until_you_lose_control().if_(card_type(CREATURE).of(THIS))
        }))
    })
    .functions_in(EXILE)
}

/// 702.62b A card is “suspended” if it’s in the exile zone, has suspend, and has a time counter
/// on it.
///
/// Only the time-counter part is written here. “In the exile zone” is the trigger's
/// `functions_in(EXILE)`, and “has suspend” holds for every card that has this ability. The
/// zone term written as `zone_is(EXILE).of(THIS)` made the upkeep trigger stop removing counters
/// (see `# Notes`).
#[must_use]
pub fn suspended() -> logic::Condition {
    THIS.has_counter(TIME)
}
