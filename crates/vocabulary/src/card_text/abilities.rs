#[path = "../terms/typed_trigger.rs"]
pub mod typed_trigger;

use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

#[must_use]
pub fn whenever(
    trigger: impl Into<terms::Trigger>,
    effect: logic::Effect,
) -> terms::TriggeredAbility {
    let trigger = trigger.into();
    terms::TriggeredAbility {
        event: trigger.event,
        intervening_if: trigger.intervening_if,
        effect,
    }
}

#[must_use]
pub(crate) fn whenever_roles<E: logic::RoleSet>(
    trigger: typed_trigger::TypedTrigger<E>,
    effect: impl FnOnce(E::Handle) -> logic::Effect,
) -> terms::TriggeredAbility
where
    E::Handle: Default,
{
    let trigger = trigger.trigger;
    terms::TriggeredAbility {
        event: trigger.event,
        intervening_if: trigger.intervening_if,
        effect: effect(E::Handle::default()),
    }
}

#[must_use]
pub fn at(trigger: impl Into<terms::Trigger>, effect: logic::Effect) -> terms::TriggeredAbility {
    whenever(trigger, effect)
}

#[must_use]
pub fn when(trigger: impl Into<terms::Trigger>, effect: logic::Effect) -> terms::TriggeredAbility {
    whenever(trigger, effect)
}

#[must_use]
pub const fn untap() -> terms::PermanentActivation {
    terms::PermanentActivation::Untap
}

#[must_use]
pub fn activated(
    cost: impl Into<terms::ActivationCost>,
    effect: logic::Effect,
) -> terms::ActivatedAbility {
    terms::ActivatedAbility::Effect {
        cost: cost.into(),
        effect: Box::new(effect),
    }
}

#[must_use]
pub fn tap_add(produces: logic::ManaType) -> terms::ActivatedAbility {
    terms::ActivatedAbility::Mana {
        cost: terms::ActivationCost {
            mana: logic::Cost::default(),
            permanent: Some(terms::PermanentActivation::Tap),
        },
        produces,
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
