use crate::card_text;
use crate::logic;

/// Every keyword ability the engine knows.
pub const ALL: &[fn() -> logic::Keyword] = &[
    card_text::battle_cry,
    card_text::deathtouch,
    card_text::defender,
    card_text::double_strike,
    card_text::exalted,
    card_text::fear,
    card_text::first_strike,
    card_text::flash,
    card_text::flying,
    card_text::forestwalk,
    card_text::haste,
    card_text::hexproof,
    card_text::horsemanship,
    card_text::indestructible,
    card_text::infect,
    card_text::intimidate,
    card_text::islandwalk,
    card_text::lifelink,
    card_text::mountainwalk,
    card_text::plainswalk,
    card_text::prowess,
    card_text::reach,
    card_text::shadow,
    card_text::shroud,
    card_text::swampwalk,
    card_text::trample,
    card_text::vigilance,
    card_text::wither,
];
