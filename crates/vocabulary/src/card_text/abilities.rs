use crate::cards;
use crate::effects;
use crate::events;
use crate::rules;
use crate::terms;

#[must_use]
pub fn whenever(
    trigger: impl Into<terms::Trigger>,
    effect: effects::Effect,
) -> terms::TriggeredAbility {
    let trigger = trigger.into();
    terms::TriggeredAbility {
        event: trigger.event,
        intervening_if: trigger.intervening_if,
        effect,
    }
}

#[must_use]
pub fn at(trigger: impl Into<terms::Trigger>, effect: effects::Effect) -> terms::TriggeredAbility {
    whenever(trigger, effect)
}

#[must_use]
pub fn when(
    trigger: impl Into<terms::Trigger>,
    effect: effects::Effect,
) -> terms::TriggeredAbility {
    whenever(trigger, effect)
}

#[must_use]
pub const fn tap_add(produces: cards::ManaType) -> terms::ActivatedAbility {
    terms::ActivatedAbility {
        cost: terms::ActivationCost::Tap,
        produces,
    }
}

#[must_use]
pub fn opening_hand_action(then: impl Into<rules::Then>) -> terms::StaticAbility {
    terms::StaticAbility::Replacement(terms::Replacement::Rule(Box::new(rules::RuleChange {
        target: rules::Target::event::<rules::Hooked<events::OpeningHandAction>>(),
        change: rules::Change::Hook {
            holder: rules::Hooked::<events::OpeningHandAction>::CARD.into(),
            when: rules::always(),
            then: then.into(),
        },
    })))
}

#[must_use]
pub fn begin_the_game_with_it_on_the_battlefield() -> terms::StaticAbility {
    opening_hand_action(rules::may(
        rules::EventTemplate::BeginTheGameOnTheBattlefield,
    ))
}
