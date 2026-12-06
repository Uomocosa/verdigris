pub mod card_text;
pub mod datalog;
pub mod definitions;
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
    ANGEL, ANY, ARTIFACT, AURA, BATTLEFIELD, BEGINNING_OF_COMBAT, BIRD, BLACK, BLUE, CAT, CLEANUP,
    COMBAT_DAMAGE, CREATURE, DAMAGE_MARKED, DECLARE_ATTACKERS, DECLARE_BLOCKERS, DEFINITIONS, DRAW,
    ELDRAZI, ELF, ENCHANTMENT, END_OF_COMBAT, END_STEP, EQUIPMENT, EXILE, FOREST, GERM, GRAVEYARD,
    GREEN, HAND, HUMAN, INSECT, INSTANT, ISLAND, JACKAL, KITHKIN, KNIGHT, LAND, LIBRARY,
    LOSES_LIFE, MAIN_1, MAIN_2, MINUS_ONE_MINUS_ONE, MONK, MONSTROUS, MOUNTAIN, MUTANT, OPPONENT,
    OX, PHYREXIAN, PLAINS, PLANESWALKER, PLAYER, PLUS_ONE_PLUS_ONE, POISON, REBEL, RED, RENOWNED,
    RESOLUTION_CAUSE, SAMURAI, SCOUT, SNAKE, SOLDIER, SORCERY, SPIRIT, STACK, SWAMP, THIS, UNTAP,
    UPKEEP, WARRIOR, WHITE, WIZARD, WOLF, YOU, ZOMBIE,
};
pub use definitions::{
    ATTACKS, ATTACKS_ALONE, ATTACKS_AND_ISNT_BLOCKED, BECOMES_BLOCKED, BLOCKS, BLOCKS_A_CREATURE,
    CAST, DEALS_COMBAT_DAMAGE, DIES, ENTERS, FIRST_STRIKE_DAMAGE_STEP, GAINS_LIFE, LETHAL_DAMAGE,
    REGULAR_DAMAGE_STEP,
};

#[cfg(feature = "testing")]
pub mod testing;

#[path = "../mtds/mod.rs"]
mod mtds;
