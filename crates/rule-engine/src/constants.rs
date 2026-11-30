use crate::actions;
use crate::cards;
use crate::rules;

/// Guards the 117.5 loop against an endless chain of state-based actions.
pub const MAX_STATE_BASED_PASSES: u32 = 64;

pub const DAMAGE_MARKED: rules::ResultId = rules::ResultId("120.3e/damage-marked");
/// 107.4b Generic mana in costs can be paid with any type of mana. Which mana pays the generic
/// part is the player's choice (601.2h); this is the deterministic order used for now, after
/// spending colorless mana first.
pub const GENERIC_COST_COLOR_ORDER: [cards::Color; 5] = [
    cards::Color::White,
    cards::Color::Blue,
    cards::Color::Black,
    cards::Color::Red,
    cards::Color::Green,
];

pub const LEGEND: actions::ChoiceId = actions::ChoiceId("704.5j");

pub const TARGET: actions::ChoiceId = actions::ChoiceId("601.2c");

pub const DEFENDING_PLAYER: actions::ChoiceId = actions::ChoiceId("507.1");

pub const ORDER_TRIGGERS: actions::ChoiceId = actions::ChoiceId("603.3b");

pub const GRAVEYARD_ORDER: actions::ChoiceId = actions::ChoiceId("404.3");
