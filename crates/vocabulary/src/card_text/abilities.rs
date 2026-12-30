#[path = "../terms/typed_trigger.rs"]
pub mod typed_trigger;

use crate::ENTER_WITH_LORE;
use crate::LORE;
use crate::LORE_COUNTER_PUT;
use crate::THIS;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

#[must_use]
pub fn whenever<E: logic::RoleSet, F, R>(
    trigger: impl Into<typed_trigger::TypedTrigger<E>>,
    effect: F,
) -> terms::TriggeredAbility
where
    E::Handle: Default,
    F: FnOnce(E::Handle) -> R,
    R: Into<logic::Effect>,
{
    let trigger = trigger.into().trigger;
    terms::TriggeredAbility {
        pair: None,
        keyword: None,
        event: trigger.event,
        intervening_if: trigger.intervening_if,
        effect: effect(E::Handle::default()).into(),
        functions_in: None,
    }
}

#[must_use]
pub fn at<E: logic::RoleSet, F, R>(
    trigger: impl Into<typed_trigger::TypedTrigger<E>>,
    effect: F,
) -> terms::TriggeredAbility
where
    E::Handle: Default,
    F: FnOnce(E::Handle) -> R,
    R: Into<logic::Effect>,
{
    whenever(trigger, effect)
}

#[must_use]
pub fn when<E: logic::RoleSet, F, R>(
    trigger: impl Into<typed_trigger::TypedTrigger<E>>,
    effect: F,
) -> terms::TriggeredAbility
where
    E::Handle: Default,
    F: FnOnce(E::Handle) -> R,
    R: Into<logic::Effect>,
{
    whenever(trigger, effect)
}

#[must_use]
pub fn chapter<F, R>(n: u32, effect: F) -> terms::TriggeredAbility
where
    F: FnOnce(logic::NoRoles) -> R,
    R: Into<logic::Effect>,
{
    let threshold = i32::try_from(n).unwrap_or(i32::MAX);
    let put_on = LORE_COUNTER_PUT
        & card_text::counters(LORE)
            .of(events::PutCounters::RECIPIENT)
            .is(card_text::exactly(threshold));
    let entering_object = terms::ArgRef::NewObjectIn {
        object: events::MoveToZone::OBJECT,
        zone: events::MoveToZone::TO,
    };
    let entering = ENTER_WITH_LORE
        & card_text::counters(LORE).of(entering_object).is(card_text::exactly(threshold));
    let definition: logic::Definition<logic::NoRoles> = put_on.erase() | entering.erase();
    whenever(THIS.provided(definition), effect)
}

#[must_use]
pub const fn untap() -> terms::PermanentActivation {
    terms::PermanentActivation::Untap
}

#[must_use]
pub fn activated(
    cost: impl Into<logic::Cost>,
    effect: impl Into<logic::Effect>,
) -> terms::ActivatedAbility {
    terms::ActivatedAbility::Effect {
        cost: cost.into(),
        effect: Box::new(effect.into()),
        zone: terms::ZoneName::Battlefield,
        timing: terms::Timing::Instant,
        instructions: terms::ActivationInstructions::default(),
        keyword: None,
    }
}

#[must_use]
pub fn special_action(
    cost: impl Into<logic::Cost>,
    effect: impl Into<logic::Effect>,
) -> terms::SpecialAction {
    terms::SpecialAction {
        cost: cost.into(),
        effect: effect.into(),
        functions_in: None,
        only_if: None,
    }
}

#[must_use]
pub fn tap_add(produces: logic::ManaType) -> terms::ActivatedAbility {
    terms::ActivatedAbility::Mana {
        cost: logic::Cost::from(card_text::tap(THIS)),
        produces,
        zone: terms::ZoneName::Battlefield,
        timing: terms::Timing::Instant,
    }
}

#[must_use]
pub fn opening_hand_action(then: impl Into<terms::Then>) -> terms::StaticAbility {
    terms::StaticAbility::Replacement(terms::Replacement::Rule(Box::new(terms::RuleChange {
        target: terms::Target::event::<logic::Hooked<events::OpeningHandAction>>(),
        change: terms::Change::Hook {
            holder: logic::Hooked::<events::OpeningHandAction>::CARD.into(),
            when: card_text::always(),
            then: then.into(),
            cause: terms::EventId(""),
        },
    })))
}

#[must_use]
pub fn begin_the_game_with_it_on_the_battlefield() -> terms::StaticAbility {
    opening_hand_action(card_text::may(
        card_text::begin_the_game_on_the_battlefield(),
    ))
}
