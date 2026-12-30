use bevy::prelude::{Commands, Entity, MessageWriter};

use crate::actions;
use crate::cards;
use crate::stack;
use magic_vocabulary::terms;

pub fn offer_additional_costs(
    pending: &stack::PendingFreeCast,
    commands: &mut Commands,
    asks: &mut MessageWriter<actions::Ask>,
    moved: Entity,
    additional: Vec<terms::ActionCost>,
) -> bool {
    let additional: Vec<terms::ActionCost> = additional
        .into_iter()
        .filter(|cost| cost.when == terms::AdditionalCostWhen::Announced)
        .collect();
    if additional.is_empty() {
        return false;
    }
    commands.entity(moved).insert((
        stack::CastWithAdditionalCosts {
            paid: Vec::new(),
            mana: cards::Mana::default(),
            parts: Vec::new(),
            part_costs: Vec::new(),
            pending: additional,
        },
        stack::CastingStage::AwaitingAdditionalCostChoice,
    ));
    asks.write(actions::Ask(actions::Choice::Pick(
        actions::PickChoice::from_may(pending.player, moved, Some(moved)),
    )));
    true
}

// no test_usage necessary
