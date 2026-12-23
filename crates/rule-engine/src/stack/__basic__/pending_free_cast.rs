use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Commands, Entity, MessageWriter};

use crate::Attempt;
use crate::actions;
use crate::datalog;
use crate::events;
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
    pub ripple: bool,
    pub amount: u32,
    pub cost: Option<vocabulary::terms::AlternativeCost>,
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
        additional: Vec<vocabulary::terms::AdditionalCost>,
    ) -> bool {
    }
}

impl PendingFreeCast {
    pub fn put_on_bottom_of_library(
        &self,
        moves: &mut MessageWriter<Attempt<events::MoveToZone>>,
        cards_in_order: &[(Entity, Entity)],
        library: Entity,
        cause: rules::EventId,
    ) {
        for &(card, from) in cards_in_order {
            moves.write(Attempt(events::MoveToZone {
                exiled_by: None,
                object: card,
                to: library,
                from: Some(from),
                cause,
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                then: None,
            }));
        }
    }
    pub(crate) fn insert_unpaid_cost(
        commands: &mut Commands,
        moved: Entity,
        alternative: &vocabulary::terms::AlternativeCost,
    ) {
        commands.entity(moved).insert(stack::UnpaidCost {
            mana: alternative.mana,
            permanent: None,
            self_cost: None,
            tap_others: None,
            exile_materials: None,
        });
        if alternative.parts.is_empty() {
            commands.entity(moved).insert(stack::CastingStage::AwaitingPayment);
        } else {
            commands.entity(moved).insert(stack::UnpaidCastCostParts {
                parts: alternative
                    .parts
                    .iter()
                    .cloned()
                    .map(|part| stack::UnpaidCastCostPart {
                        part,
                        origin: stack::CastCostOrigin::Alternative,
                    })
                    .collect(),
                chosen: Vec::new(),
            });
        }
    }
}
