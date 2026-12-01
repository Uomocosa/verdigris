pub mod abilities;
pub mod actions;
pub mod cards;
pub mod counters;
pub mod damage;
pub mod datalog;
pub mod effects;
pub mod keywords;
pub mod players;
pub mod rules;
pub mod statics;

#[path = "../__events__/mod.rs"]
pub mod events;
pub mod turns;
pub mod zones;

mod constants;
pub use constants::{
    ASSIGNS_AGAIN, BATTLEFIELD, BEGINNING_OF_COMBAT, CLEANUP, COMBAT_DAMAGE, DECLARE_ATTACKERS,
    DECLARE_BLOCKERS, DRAW, END, END_OF_COMBAT, EXILE, FIRST_COMBAT_DAMAGE_STEP, GRAVEYARD, HAND,
    LIBRARY, LOSES_LIFE, MAIN_1, MAIN_2, MINUS_ONE_MINUS_ONE, OPPONENT, PLUS_ONE_PLUS_ONE,
    RESOLUTION_CAUSE, STACK, THIS, UNTAP, UPKEEP, YOU,
};
pub use effects::{
    another_creature, any_target, creature, creature_spell, enchantment, instant_spell,
    nonblack_creature, noncreature_spell, spell,
};
pub use rules::PLAYER;

#[cfg(feature = "testing")]
pub mod testing;

#[path = "../__methods__/mod.rs"]
mod methods;
