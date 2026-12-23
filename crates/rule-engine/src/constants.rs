use crate::actions;
use crate::cards;

/// Guards the 117.5 loop against an endless chain of state-based actions.
pub const MAX_STATE_BASED_PASSES: u32 = 64;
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

pub const SPLICE: actions::ChoiceId = actions::ChoiceId("702.47a");

pub const DEFENDING_PLAYER: actions::ChoiceId = actions::ChoiceId("507.1");

pub const ORDER_TRIGGERS: actions::ChoiceId = actions::ChoiceId("603.3b");

pub const GRAVEYARD_ORDER: actions::ChoiceId = actions::ChoiceId("404.3");

/// The shared yes/no choice of an optional instruction (603.5, 608.2d, 103.6).
///
/// 603.5. Some triggered abilities’ effects are optional (they contain “may,” as in “At the
/// beginning of your upkeep, you may draw a card”). These abilities go on the stack when they
/// trigger, regardless of whether their controller intends to exercise the ability’s option or
/// not. The choice is made when the ability resolves.
/// 608.2d. If an effect of a spell or ability offers any choices other than choices already made
/// as part of casting the spell, activating the ability, or otherwise putting the spell or ability
/// on the stack, the player announces these while applying the effect. The player can’t choose an
/// option that’s illegal or impossible.
/// 103.6. Some cards allow a player to take actions with them from their opening hand. Once the
/// mulligan process (see rule 103.5) is complete, the starting player may take any such actions in
/// any order. Then each other player in turn order may do the same.
pub const MAY: actions::ChoiceId = actions::ChoiceId("may");
