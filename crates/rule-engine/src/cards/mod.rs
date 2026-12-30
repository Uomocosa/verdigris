#[path = "__basic__/mod.rs"]
mod basic;

#[path = "__traits__/mod.rs"]
pub mod traits;

pub use magic_vocabulary::card_text::cards::{
    artifact_creature, conspiracy, creature, instant, land, sorcery,
};
pub use magic_vocabulary::logic::Band;
pub use magic_vocabulary::logic::Blocking;
pub use magic_vocabulary::logic::Designations;
pub use magic_vocabulary::logic::EffectiveColors;
pub use magic_vocabulary::logic::EffectiveSubtypes;
pub use magic_vocabulary::logic::Subtypes;
pub use magic_vocabulary::terms::PairedWith;
pub use magic_vocabulary::terms::SubtypeId;
pub use magic_vocabulary::terms::{
    Attacking, Bestowed, Blocked, ChosenToAttack, Commander, CommanderCastsFromCommandZone,
    Controller, Creature, Enchanting, EnteredUnder, EnteringTapped, FaceDown,
    FaceDownCharacteristics, HadFirstStrikeAsDamageBegan, HiddenAgendaNames, MergedComponents,
    OnBattlefield, Owner, PhasedOut, PhasedOutIndirectly, Prototyped, SplitCast, SummoningSick,
    Tapped, Token, WorldSince,
};
pub use magic_vocabulary::terms::{CardId, CardName};
pub use magic_vocabulary::terms::{CardType, Color, InCombat, ManaSymbol, Supertype};
pub use magic_vocabulary::terms::{CurrentMarkers, CurrentMarkersItem};
pub use magic_vocabulary::terms::{EffectivePT, TriggeredAtStep};
pub use magic_vocabulary::terms::{ExileLink, LinkedObjects};
pub use magic_vocabulary::{
    ANGEL, AURA, CAT, ELF, FOREST, HUMAN, ISLAND, MONK, MOUNTAIN, PLAINS, SCOUT, SOLDIER, SPIRIT,
    SWAMP, WIZARD, WOLF,
};

pub use magic_vocabulary::logic::BlockedBy;
pub use magic_vocabulary::logic::Mana;
pub use magic_vocabulary::terms::PowerToughness;

pub use magic_vocabulary::logic::CardDefinition;

mod characteristics;
pub use characteristics::Characteristics;

pub use magic_vocabulary::logic::LandType;

mod mana_pool;
pub use basic::enums::AutoPay;
pub use basic::structs::HybridColorChoice;
pub use mana_pool::ManaPool;

pub use magic_vocabulary::logic::ManaType;

pub use magic_vocabulary::logic::TypeLine;
