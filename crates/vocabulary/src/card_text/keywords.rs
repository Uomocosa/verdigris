use crate::FOREST;
use crate::ISLAND;
use crate::MOUNTAIN;
use crate::PLAINS;
use crate::SWAMP;
use crate::card_text;
use crate::logic;

pub use crate::keywords::{
    deathtouch, defender, double_strike, enchant, fear, first_strike, flash, flying, haste,
    hexproof, horsemanship, indestructible, infect, intimidate, landwalk, lifelink, reach, shadow,
    shroud, trample, vigilance, wither,
};

#[must_use]
pub fn swampwalk() -> logic::Keyword {
    landwalk(card_text::land() & logic::Filter::subtype(SWAMP))
}

#[must_use]
pub fn islandwalk() -> logic::Keyword {
    landwalk(card_text::land() & logic::Filter::subtype(ISLAND))
}

#[must_use]
pub fn forestwalk() -> logic::Keyword {
    landwalk(card_text::land() & logic::Filter::subtype(FOREST))
}

#[must_use]
pub fn mountainwalk() -> logic::Keyword {
    landwalk(card_text::land() & logic::Filter::subtype(MOUNTAIN))
}

#[must_use]
pub fn plainswalk() -> logic::Keyword {
    landwalk(card_text::land() & logic::Filter::subtype(PLAINS))
}
