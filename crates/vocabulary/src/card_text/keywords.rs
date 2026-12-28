use crate::FOREST;
use crate::ISLAND;
use crate::MOUNTAIN;
use crate::PLAINS;
use crate::SWAMP;
use crate::card_text;
use crate::logic;

pub use crate::keywords::{
    a_card, a_food, a_tapped_fish, absorb, affinity_for, afflict, afterlife, aftermath, amplify,
    an_extra_turn, an_octopus, annihilator, aura_swap, backup, banding, bands_with_other, bargain,
    battle_cry, bestow, blitz, bloodthirst, boast, bushido, buyback, champion, changeling, cipher,
    compleated, craft, cumulative_upkeep, cycling, dash, daybound, deathtouch, defender, dethrone,
    devoid, devour, devour_quality, disguise, disturb, double_strike, dredge, echo, embalm,
    enchant, encore, entwine, equip, escalate, escape, escapes_with, eternalize, evoke, evolve,
    exalted, exhaust, exploit, extort, fabricate, fading, fear, first_strike, flanking, flash,
    flying, for_mirrodin, forecast, fortify, freerunning, frenzy, fuse, gift, graft, haste, haunt,
    hexproof, hexproof_from, hideaway, horsemanship, impending, indestructible, infect, infinity,
    ingest, intimidate, job_select, kicker, landwalk, level_up, lifelink, living_weapon, madness,
    max_speed, megamorph, melee, menace, mentor, miracle, mobilize, modular,
    more_than_meets_the_eye, morph, multikicker, mutate, myriad, nightbound, ninjutsu, offspring,
    outlast, persist, poisonous, protection, prototype, prowess, prowl, rampage, ravenous, reach,
    read_ahead, reconfigure, recover, reinforce, renown, replicate, riot, saddle, scavenge, shadow,
    shroud, skulk, solved, soulbond, soulshift, space_sculptor, splice_onto, spree, squad,
    start_your_engines, station, sunburst, surge, tiered, to_solve, toxic, training, trample,
    transfigure, transmute, tribute, typecycling, undying, unleash, vanishing, vigilance, visit,
    ward, was_gift_promised, wither,
};

#[must_use]
pub fn swampwalk() -> logic::Keyword {
    landwalk(card_text::land() & card_text::subtype(SWAMP))
}

#[must_use]
pub fn islandwalk() -> logic::Keyword {
    landwalk(card_text::land() & card_text::subtype(ISLAND))
}

#[must_use]
pub fn forestwalk() -> logic::Keyword {
    landwalk(card_text::land() & card_text::subtype(FOREST))
}

#[must_use]
pub fn mountainwalk() -> logic::Keyword {
    landwalk(card_text::land() & card_text::subtype(MOUNTAIN))
}

#[must_use]
pub fn mountaincycling(cost: logic::Mana) -> logic::Keyword {
    typecycling(card_text::subtype(MOUNTAIN), cost)
}

#[must_use]
pub fn plainswalk() -> logic::Keyword {
    landwalk(card_text::land() & card_text::subtype(PLAINS))
}
