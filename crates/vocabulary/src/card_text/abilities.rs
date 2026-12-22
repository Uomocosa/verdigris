#[path = "../terms/typed_trigger.rs"]
pub mod typed_trigger;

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
pub const fn tap_this() -> terms::PermanentActivation {
    terms::PermanentActivation::Tap
}

#[must_use]
pub const fn untap() -> terms::PermanentActivation {
    terms::PermanentActivation::Untap
}

#[must_use]
pub const fn discard_this() -> terms::SelfCost {
    terms::SelfCost::Discard
}

#[must_use]
pub const fn exile_this() -> terms::SelfCost {
    terms::SelfCost::Exile
}

#[must_use]
pub const fn reveal_this() -> terms::SelfCost {
    terms::SelfCost::Reveal
}

#[must_use]
pub const fn sacrifice_this() -> terms::SelfCost {
    terms::SelfCost::Sacrifice
}

#[must_use]
pub fn activated(
    cost: impl Into<terms::ActivationCost>,
    effect: logic::Effect,
) -> terms::ActivatedAbility {
    terms::ActivatedAbility::Effect {
        cost: cost.into(),
        effect: Box::new(effect),
        zone: terms::ZoneName::Battlefield,
        timing: terms::Timing::Instant,
        instructions: terms::ActivationInstructions::default(),
    }
}

#[must_use]
pub fn tap_add(produces: logic::ManaType) -> terms::ActivatedAbility {
    terms::ActivatedAbility::Mana {
        cost: terms::ActivationCost {
            mana: logic::Cost::default(),
            permanent: Some(terms::PermanentActivation::Tap),
            self_cost: None,
            tap_others: None,
            return_to_hand: None,
        },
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
        },
    })))
}

#[must_use]
pub fn begin_the_game_with_it_on_the_battlefield() -> terms::StaticAbility {
    opening_hand_action(card_text::may(
        card_text::begin_the_game_on_the_battlefield(),
    ))
}
