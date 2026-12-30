use bevy::prelude::{Component, Entity};

use crate::effects;
use crate::events;
use crate::rules;
use crate::stack;
use magic_vocabulary::terms;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct AbilityOnStack {
    pub source: Entity,
    pub intervening_if: Option<rules::Condition>,
    pub effect: effects::Effect,
    pub event_args: stack::TriggerEventArgs,
    pub looks_back: bool,
    pub activation: Option<events::Activate>,
    pub pair: Option<terms::LinkPair>,
    pub keyword: Option<terms::KeywordId>,
}

impl From<stack::PendingTrigger> for AbilityOnStack {
    fn from(trigger: stack::PendingTrigger) -> Self {
        Self {
            source: trigger.source,
            intervening_if: trigger.ability.intervening_if,
            effect: trigger.ability.effect,
            event_args: trigger.event_args,
            looks_back: trigger.looks_back,
            activation: None,
            pair: trigger.ability.pair,
            keyword: trigger.ability.keyword,
        }
    }
}
