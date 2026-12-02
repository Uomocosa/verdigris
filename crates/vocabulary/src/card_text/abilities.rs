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
        provided: trigger.provided,
        intervening_if: trigger.intervening_if,
        effect,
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
pub const fn tap_add(produces: logic::ManaType) -> terms::ActivatedAbility {
    terms::ActivatedAbility {
        cost: terms::ActivationCost::Tap,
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
        terms::EventTemplate::BeginTheGameOnTheBattlefield,
    ))
}
