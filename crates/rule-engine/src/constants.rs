use crate::actions;
use crate::cards;
use crate::sdk;
use crate::zones;

/// Guards the 117.5 loop against an endless chain of state-based actions.
pub const MAX_STATE_BASED_PASSES: u32 = 64;
/// 107.4b Numerical symbols (such as {1}) and variable symbols (such as {X}) represent generic
/// mana in costs. Generic mana in costs can be paid with any type of mana. For more information
/// about {X}, see rule 107.3.
///
/// Which mana pays the generic part is the player's choice (601.2h); this is the deterministic
/// order used for now, after spending colorless mana first.
pub const GENERIC_COST_COLOR_ORDER: [cards::Color; 5] = [
    cards::Color::White,
    cards::Color::Blue,
    cards::Color::Black,
    cards::Color::Red,
    cards::Color::Green,
];

pub const LIBRARY: sdk::OwnedZone = sdk::OwnedZone(zones::ZoneName::Library);
pub const HAND: sdk::OwnedZone = sdk::OwnedZone(zones::ZoneName::Hand);
pub const GRAVEYARD: sdk::OwnedZone = sdk::OwnedZone(zones::ZoneName::Graveyard);
pub const BATTLEFIELD: sdk::OwnedZone = sdk::OwnedZone(zones::ZoneName::Battlefield);
pub const EXILE: sdk::OwnedZone = sdk::OwnedZone(zones::ZoneName::Exile);
pub const COMMAND: sdk::OwnedZone = sdk::OwnedZone(zones::ZoneName::Command);
pub const OWNER: sdk::ZoneOwner = sdk::ZoneOwner::Owners;

pub const CONTROLLER: sdk::Controller = sdk::Controller;

pub const TARGET: actions::ChoiceId = actions::ChoiceId("601.2c");

pub const SPLICE: actions::ChoiceId = actions::ChoiceId("702.47a");

pub const DEFENDING_PLAYER: actions::ChoiceId = actions::ChoiceId("507.1");

pub const ORDER_TRIGGERS: actions::ChoiceId = actions::ChoiceId("603.3b");

pub const GRAVEYARD_ORDER: actions::ChoiceId = actions::ChoiceId("404.3");

pub const COMMANDER_RETURN: actions::ChoiceId = actions::ChoiceId("903.9a/commander-return");

/// The shared yes/no choice of an optional instruction (603.5, 608.2d, 103.6).
///
/// 603.5. Some triggered abilities’ effects are optional (they contain “may,” as in “At the
/// beginning of your upkeep, you may draw a card”). These abilities go on the stack when they
/// trigger, regardless of whether their controller intends to exercise the ability’s option or
/// not. The choice is made when the ability resolves.
/// 608.2d If an effect of a spell or ability offers any choices other than choices already made
/// as part of casting the spell, activating the ability, or otherwise putting the spell or ability
/// on the stack, the player announces these while applying the effect. The player can’t choose an
/// option that’s illegal or impossible, with the exception that having a library with no cards in
/// it doesn’t make drawing a card an impossible action (see rule 121.3). If an effect divides or
/// distributes something, such as damage or counters, as a player chooses among any number of
/// untargeted players and/or objects, the player chooses the amount and division such that each
/// chosen player or object receives at least one of whatever is being divided. (Note that if an
/// effect divides or distributes something, such as damage or counters, as a player chooses among
/// some number of target objects and/or players, the amount and division were determined as the
/// spell or ability was put onto the stack rather than at this time; see rule 601.2d.)
/// 103.6. Some cards allow a player to take actions with them from their opening hand. Once the
/// mulligan process (see rule 103.5) is complete, the starting player may take any such actions in
/// any order. Then each other player in turn order may do the same.
pub const MAY: actions::ChoiceId = actions::ChoiceId("may");
