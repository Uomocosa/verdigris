pub mod abilities;
pub mod actions;
pub mod card_text;
pub mod cards;
pub mod counters;
pub mod damage;
pub mod effects;
pub mod events;
pub mod keywords;
pub mod logic;
pub mod players;
pub mod rules;
pub mod statics;
pub mod terms;
pub mod turns;
pub mod zones;

mod constants;
pub use constants::{
    ASSIGNS_AGAIN, BATTLEFIELD, BEGINNING_OF_COMBAT, CLEANUP, COMBAT_DAMAGE, DAMAGE_MARKED,
    DECLARE_ATTACKERS, DECLARE_BLOCKERS, DRAW, END, END_OF_COMBAT, EXILE, FIRST_COMBAT_DAMAGE_STEP,
    GRAVEYARD, HAND, LIBRARY, LOSES_LIFE, MAIN_1, MAIN_2, MINUS_ONE_MINUS_ONE, OPPONENT,
    PLUS_ONE_PLUS_ONE, RESOLUTION_CAUSE, STACK, THIS, UNTAP, UPKEEP, YOU,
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
