use crate::FOREST;
use crate::ISLAND;
use crate::MOUNTAIN;
use crate::PLAINS;
use crate::SWAMP;
use crate::card_text;
use crate::logic;

pub use crate::keywords::{
    ABSORB, AFFINITY_FOR, AFFLICT, AFTERLIFE, AFTERMATH, AMPLIFY, ANNIHILATOR, ASCEND, ASSIST,
    AURA_SWAP, AWAKEN, BACKUP, BANDING, BANDS_WITH_OTHER, BARGAIN, BATTLE_CRY, BESTOW, BLITZ,
    BLOODTHIRST, BOAST, BUSHIDO, BUYBACK, CASCADE, CASUALTY, CHAMPION, CHANGELING,
    CHOOSE_A_BACKGROUND, CIPHER, CLEAVE, COMPANION, COMPLEATED, CONSPIRE, CONVOKE, CRAFT, CREW,
    CUMULATIVE_UPKEEP, CYCLING, DASH, DAYBOUND, DEATHTOUCH, DECAYED, DEFENDER, DELVE, DEMONSTRATE,
    DETHRONE, DEVOID, DEVOUR, DEVOUR_QUALITY, DISGUISE, DISTURB, DOCTORS_COMPANION, DOUBLE_AGENDA,
    DOUBLE_STRIKE, DREDGE, ECHO, EMBALM, EMERGE, EMERGE_FROM, ENCHANT, ENCORE, ENLIST, ENTWINE,
    EPIC, EQUIP, ESCALATE, ESCAPE, ETERNALIZE, EVOKE, EVOLVE, EXALTED, EXHAUST, EXTORT, FABRICATE,
    FADING, FEAR, FIRST_STRIKE, FLANKING, FLASH, FLASHBACK, FLYING, FOR_MIRRODIN, FORECAST,
    FORETELL, FORTIFY, FREERUNNING, FRENZY, FRIENDS_FOREVER, FUSE, GIFT, GRAFT, GRAVESTORM,
    HARMONIZE, HASTE, HAUNT, HEXPROOF, HEXPROOF_FROM, HIDDEN_AGENDA, HIDEAWAY, HORSEMANSHIP,
    IMPENDING, IMPROVISE, INDESTRUCTIBLE, INFECT, INGEST, INTIMIDATE, JOB_SELECT, JUMP_START,
    KICKER, LANDWALK, LEVEL_UP, LIFELINK, LIVING_METAL, LIVING_WEAPON, MADNESS, MAX_SPEED, MAYHEM,
    MEGAMORPH, MELEE, MENACE, MENTOR, MIRACLE, MOBILIZE, MODULAR, MORE_THAN_MEETS_THE_EYE, MORPH,
    MULTIKICKER, MYRIAD, NIGHTBOUND, NINJUTSU, OFFERING, OFFSPRING, OUTLAST, OVERLOAD, PARTNER,
    PARTNER_WITH, PERSIST, PHASING, PLOT, POISONOUS, PROTECTION, PROTOTYPE, PROVOKE, PROWESS,
    PROWL, RAMPAGE, RAVENOUS, REACH, READ_AHEAD, REBOUND, RECONFIGURE, RECOVER, REINFORCE, RENOWN,
    REPLICATE, RETRACE, RIOT, RIPPLE, SADDLE, SCAVENGE, SHADOW, SHROUD, SKULK, SOULBOND, SOULSHIFT,
    SPACE_SCULPTOR, SPECTACLE, SPLICE_ONTO, SPLIT_SECOND, SPREE, SQUAD, START_YOUR_ENGINES,
    STATION, STORM, SUNBURST, SURGE, SUSPEND, TIERED, TO_SOLVE, TOXIC, TRAINING, TRAMPLE,
    TRANSFIGURE, TRANSMUTE, TRIBUTE, TYPECYCLING, UMBRA_ARMOR, UNDAUNTED, UNDYING, UNEARTH,
    UNLEASH, VANISHING, VIGILANCE, WARD, WARP, WEB_SLINGING, WITHER, a_card, a_tapped_fish, absorb,
    affinity_for, afflict, afterlife, aftermath, amplify, annihilator, aura_swap, backup, banding,
    bands_with_other, bargain, battle_cry, bestow, blitz, bloodthirst, boast, bushido, buyback,
    champion, changeling, cipher, compleated, craft, cumulative_upkeep, cycling, dash, daybound,
    deathtouch, defender, dethrone, devoid, devour, devour_quality, disguise, disturb,
    double_strike, dredge, echo, embalm, enchant, encore, entwine, equip, escalate, escape,
    escapes_with, eternalize, evoke, evolve, exalted, exhaust, exploit, extort, fabricate, fading,
    fear, first_strike, flanking, flash, flying, for_mirrodin, forecast, fortify, freerunning,
    frenzy, fuse, gift, graft, haste, haunt, hexproof, hexproof_from, hideaway, horsemanship,
    impending, indestructible, infect, infinity, ingest, intimidate, job_select, kicker, landwalk,
    level_up, lifelink, living_weapon, madness, max_speed, megamorph, melee, menace, mentor,
    miracle, mobilize, modular, more_than_meets_the_eye, morph, multikicker, mutate, myriad,
    nightbound, ninjutsu, offspring, outlast, persist, poisonous, protection, prototype, prowess,
    prowl, rampage, ravenous, reach, read_ahead, reconfigure, recover, reinforce, renown,
    replicate, riot, saddle, scavenge, shadow, shroud, skulk, solved, soulbond, soulshift,
    space_sculptor, splice_onto, spree, squad, start_your_engines, station, sunburst, surge,
    tiered, to_solve, toxic, training, trample, transfigure, transmute, tribute, typecycling,
    undying, unleash, vanishing, vigilance, visit, ward, was_gift_promised, wither,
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
