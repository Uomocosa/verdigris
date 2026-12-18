use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::{Entity, MessageWriter};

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
}

#[atomic_delegates]
impl PendingFreeCast {
    pub fn cast_without_paying(
        &self,
        commands: &mut bevy::prelude::Commands,
        asks: &mut MessageWriter<actions::Ask>,
        failures: &mut datalog::TranslationFailures,
        answers: &datalog::Answers,
        cast: &stack::FreeCast,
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
                object: card,
                to: library,
                from: Some(from),
                cause,
                counters: Vec::new(),
                is_entering_tapped: false,
                then: None,
            }));
        }
    }
}
