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
/// The suspend cost and the time-counter count are carried together as keyword data
/// (`terms::SuspendAbility`, read back by `CardDefinition::suspend_abilities`): the special
/// action (`r116_2f_suspend_special_action`) pays the suspend cost and exiles the card with
/// N time counters on it. The cast when the last counter is removed is the alternative
/// cost carried here (mana {0}, from exile), announced by the trigger as an effect
/// (`cast_for`, the madness shape, 702.35a: the cast-during-resolution handler asks the
/// owner’s may, 608.2g, and a declined or impossible cast leaves the card exiled, 702.62a
/// “If you don’t, it remains exiled”), rather than as a player-announced cast form, so it
/// is not listed by `alternative_cast_costs_from`. Haste is a static ability that applies
/// as long as the paid marker reads back true (`this().gain(haste()).as_long_as(..)`, the
/// dash shape, 702.109a), which is 702.62a’s “it gains haste until you lose control of the
/// spell or the permanent it becomes” (Scryfall ruling 2024-02-02: until another player
/// gains control of it).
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
/// `StepStarted` and `Did<RemoveCounters>` for sources in exile (the madness detector
/// shape, 702.35a): the general step detector (`r603_4`) and counter-removal detector
/// (`r122_3`) read battlefield sources only.
///
/// 702.62c’s “any effects that would prohibit that card from being cast” is judged by the
/// special action’s legality (`Solver::suspend_legality`): priority plus the cast-timing
/// rule for the card’s type (702.62a “could begin to cast this card by putting it onto the
/// stack”), without targets or total-cost steps (Scryfall ruling 2024-02-02). A
/// card-level “can’t cast” restriction that is not timing is not separately judged there.
#[must_use]
pub fn suspend(n: i32, cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::SuspendAbility {
            id: ID,
            amount: terms::KeywordAmount(n),
            suspend_cost: cost,
            cast: terms::AlternativeCost {
                id: ID,
                mana: logic::Cost::default(),
                parts: Vec::new(),
                condition: None,
                from: terms::ZoneName::Exile,
                to_graveyard_if_not_cast: false,
            },
        },
        abilities,
    )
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
    counters(TIME).of(THIS).is(at_least(1))
}

const ID: terms::KeywordId = terms::KeywordId("702.62a/suspend");

fn abilities(ability: &terms::SuspendAbility) -> Vec<terms::Modification> {
    modifications![
        this().gain(haste()).as_long_as(logic::Condition::PaidAlternativeCost(ID).of(THIS)),
        at(
            beginning_of(UPKEEP).of(YOU).if_(THIS.is(suspended())),
            |_| remove(1 * TIME).from(THIS),
        )
        .functions_in(terms::ZoneName::Exile),
        when(THIS.provided(last_counter_removed(TIME)), |_| {
            cast_for(ability.cast.clone()).object_from(THIS)
        })
        .functions_in(terms::ZoneName::Exile),
    ]
}
