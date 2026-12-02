pub mod card_text;
pub mod datalog;
pub mod events;
pub mod keywords;
pub mod logic;
pub mod prelude;
pub mod terms;

mod constants;
pub use card_text::{
    another_creature, any_target, creature, creature_spell, enchantment, instant_spell,
    nonblack_creature, noncreature_spell, spell,
};
pub use constants::{
    ANGEL, ASSIGNS_AGAIN, AURA, BATTLEFIELD, BEGINNING_OF_COMBAT, CAT, CLEANUP, COMBAT_DAMAGE,
    DAMAGE_MARKED, DECLARE_ATTACKERS, DECLARE_BLOCKERS, DRAW, END, END_OF_COMBAT, EXILE,
    FIRST_COMBAT_DAMAGE_STEP, FOREST, GRAVEYARD, HAND, HUMAN, ISLAND, LIBRARY, LOSES_LIFE, MAIN_1,
    MAIN_2, MINUS_ONE_MINUS_ONE, MONK, MOUNTAIN, OPPONENT, PLAINS, PLAYER, PLUS_ONE_PLUS_ONE,
    POISON, RESOLUTION_CAUSE, SOLDIER, SPIRIT, STACK, SWAMP, THIS, UNTAP, UPKEEP, WIZARD, YOU,
};

#[cfg(feature = "testing")]
pub mod testing;

#[path = "../__methods__/mod.rs"]
mod methods;
