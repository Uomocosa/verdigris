#[path = "__basic__/mod.rs"]
mod basic;

#[path = "__traits__/mod.rs"]
pub mod traits;

pub use vocabulary::card_text::cards::{artifact_creature, creature, instant, land, sorcery};
pub use vocabulary::logic::Blocking;
pub use vocabulary::logic::EffectiveColors;
pub use vocabulary::terms::SubtypeId;
pub use vocabulary::terms::{
    Attacking, Blocked, Controller, Creature, Enchanting, HadFirstStrikeAsDamageBegan,
    OnBattlefield, Owner, SummoningSick, Tapped, Token, WorldSince,
};
pub use vocabulary::terms::{CardId, CardName};
pub use vocabulary::terms::{CardType, Color, InCombat, ManaSymbol, Supertype};
pub use vocabulary::terms::{CurrentMarkers, CurrentMarkersItem};
pub use vocabulary::terms::{EffectivePT, TriggeredAtStep, TriggeredEnters};
pub use vocabulary::{
    ANGEL, AURA, CAT, FOREST, HUMAN, ISLAND, MONK, MOUNTAIN, PLAINS, SOLDIER, SPIRIT, SWAMP, WIZARD,
};

pub use vocabulary::logic::BlockedBy;
pub use vocabulary::logic::Cost;
pub use vocabulary::terms::PowerToughness;

pub use vocabulary::terms::CardDefinition;

mod characteristics;
pub use characteristics::Characteristics;

pub use vocabulary::logic::LandType;

mod mana_pool;
pub use mana_pool::ManaPool;

pub use vocabulary::logic::ManaType;

pub use vocabulary::terms::TypeLine;
