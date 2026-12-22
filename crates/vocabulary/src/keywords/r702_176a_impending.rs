use crate::events;
use crate::prelude::*;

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
/// your end step, if this permanent’s impending cost was paid and it has a time counter on
/// it, remove a time counter from it.” Casting a spell for its impending cost follows the
/// rules for paying alternative costs in rules 601.2b and 601.2f–h.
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
/// removal is an intervening-if (603.4) trigger, checked again on resolution (608.2a).
///
/// An announced `CastForm::Alternative(702.176a/impending)` (601.2b “the player announces
/// their intentions to pay any or all of those costs”) is recorded on the spell in
/// `r601_2a` and taken exactly in `r601_2c` without asking again; legality is judged in
/// that form (601.3e). A `CastForm::Normal` cast from hand is still put the “you may pay”
/// question in `r601_2c` as before, which differs from 601.2b’s announcement as the cast
/// begins.
#[must_use]
pub fn impending(n: i32, mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::ImpendingAbility {
            id: ID,
            amount: terms::KeywordAmount(n),
            cast: terms::AlternativeCost::mana_only(ID, mana, terms::ZoneName::Hand),
        },
        abilities,
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.176a/impending");

fn abilities(ability: &terms::ImpendingAbility) -> Vec<terms::Modification> {
    let paid = || logic::Condition::PaidAlternativeCost(ID).of(THIS);
    modifications![
        enters_with(ability.amount * TIME)
            .if_(logic::Condition::PaidAlternativeCost(ID).of(events::MoveToZone::OBJECT)),
        terms::Continuous::new(
            &all(logic::Filter::source()),
            terms::Modification::Characteristic(terms::Layered::LoseTypes(vec![
                terms::CardType::Creature,
            ])),
        )
        .as_long_as(paid() & counters(TIME).of(THIS).is(at_least(1))),
        at(
            beginning_of(END_STEP).of(YOU).if_(paid() & counters(TIME).of(THIS).is(at_least(1))),
            |_| remove(1 * TIME).from(THIS),
        ),
    ]
}
