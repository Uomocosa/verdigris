use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Commands, Entity, MessageWriter};

use crate::actions;
use crate::datalog;
use crate::players;
use crate::rules;
use crate::stack;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingFreeCast {
    pub player: players::PlayerId,
    pub cause: rules::EventId,
    pub source: Entity,
    pub cards: Vec<Entity>,
    pub found: Option<Entity>,
    pub amount: u32,
    pub from: magic_vocabulary::terms::ZoneName,
    pub payment: magic_vocabulary::terms::Payment,
}

#[atomic_delegates]
impl PendingFreeCast {
    pub fn cast_during_resolution(
        &self,
        commands: &mut bevy::prelude::Commands,
        asks: &mut MessageWriter<actions::Ask>,
        failures: &mut datalog::TranslationFailures,
        answers: &datalog::Answers,
        cast: &stack::FreeCast,
    ) -> bool {
    }

    pub fn offer_additional_costs(
        &self,
        commands: &mut Commands,
        asks: &mut MessageWriter<actions::Ask>,
        moved: Entity,
        additional: Vec<magic_vocabulary::terms::ActionCost>,
    ) -> bool {
    }

    pub fn prohibited_reasons(
        &self,
        failures: &mut datalog::TranslationFailures,
        answers: &datalog::Answers,
        cast: &stack::FreeCast,
    ) -> Vec<rules::Why> {
    }

    pub fn move_to_stack(
        &self,
        commands: &mut bevy::prelude::Commands,
        answers: &datalog::Answers,
        cast: &stack::FreeCast,
    ) -> bevy::prelude::Entity {
    }
}

impl PendingFreeCast {
    pub(crate) fn insert_unpaid_cost(
        commands: &mut Commands,
        moved: Entity,
        alternative: &magic_vocabulary::terms::ActionCost,
    ) {
        commands.entity(moved).insert(stack::UnpaidCost {
            mana: alternative.pay.mana,
            permanent: None,
            self_cost: None,
            tap_others: None,
            exile_materials: None,
        });
        if alternative.pay.parts.is_empty() {
            commands.entity(moved).insert(stack::CastingStage::AwaitingPayment);
        } else {
            commands.entity(moved).insert(stack::UnpaidCastCostParts {
                parts: alternative
                    .pay
                    .parts
                    .iter()
                    .cloned()
                    .map(|part| stack::UnpaidCastCostPart {
                        part,
                        origin: stack::CastCostOrigin::Alternative,
                        cost: Some((alternative.id, alternative.instance)),
                    })
                    .collect(),
                chosen: Vec::new(),
            });
        }
    }
}
