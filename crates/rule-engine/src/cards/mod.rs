#[path = "__basic__/mod.rs"]
mod basic;

#[path = "__traits__/mod.rs"]
pub mod traits;

pub use vocabulary::card_text::cards::{
    artifact_creature, conspiracy, creature, instant, land, sorcery,
};
pub use vocabulary::logic::Band;
pub use vocabulary::logic::Blocking;
pub use vocabulary::logic::Designations;
pub use vocabulary::logic::EffectiveColors;
pub use vocabulary::logic::EffectiveSubtypes;
pub use vocabulary::logic::Subtypes;
pub use vocabulary::terms::PairedWith;
pub use vocabulary::terms::SubtypeId;
pub use vocabulary::terms::{
    Attacking, Bestowed, Blocked, ChosenToAttack, Commander, CommanderCastsFromCommandZone,
    Controller, Creature, Enchanting, EnteredUnder, EnteringTapped, FaceDown,
    FaceDownCharacteristics, HadFirstStrikeAsDamageBegan, HiddenAgendaNames, MergedComponents,
    OnBattlefield, Owner, PhasedOut, PhasedOutIndirectly, Prototyped, SplitCast, SummoningSick,
    Tapped, Token, WorldSince,
};
pub use vocabulary::terms::{CardId, CardName};
pub use vocabulary::terms::{CardType, Color, InCombat, ManaSymbol, Supertype};
pub use vocabulary::terms::{CurrentMarkers, CurrentMarkersItem};
pub use vocabulary::terms::{EffectivePT, TriggeredAtStep};
pub use vocabulary::terms::{ExileLink, LinkedObjects};
pub use vocabulary::{
    ANGEL, AURA, CAT, ELF, FOREST, HUMAN, ISLAND, MONK, MOUNTAIN, PLAINS, SCOUT, SOLDIER, SPIRIT,
    SWAMP, WIZARD, WOLF,
};

pub use vocabulary::logic::BlockedBy;
pub use vocabulary::logic::Mana;
pub use vocabulary::terms::PowerToughness;

pub use vocabulary::logic::CardDefinition;

mod characteristics;
pub use characteristics::Characteristics;

pub use vocabulary::logic::LandType;

mod mana_pool;
pub use basic::enums::AutoPay;
pub use basic::structs::HybridColorChoice;
pub use mana_pool::ManaPool;

pub use vocabulary::logic::ManaType;

pub use vocabulary::logic::TypeLine;
