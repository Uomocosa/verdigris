use crate::keywords;
use crate::logic;

#[must_use]
pub fn enchant(filter: logic::Filter) -> logic::Keyword {
    keywords::enchant::r702_5a_enchant(filter)
}

#[must_use]
pub fn indestructible() -> logic::Keyword {
    keywords::indestructible::r702_12b_indestructible()
}

#[must_use]
pub fn deathtouch() -> logic::Keyword {
    keywords::deathtouch::r702_2c_deathtouch()
}

#[must_use]
pub fn lifelink() -> logic::Keyword {
    keywords::lifelink::r702_15b_lifelink()
}

#[must_use]
pub fn trample() -> logic::Keyword {
    keywords::trample::r702_19b_r702_19d_trample()
}

#[must_use]
pub fn flying() -> logic::Keyword {
    keywords::flying::r702_9b_flying()
}

#[must_use]
pub fn horsemanship() -> logic::Keyword {
    keywords::horsemanship::r702_31b_horsemanship()
}

#[must_use]
pub fn fear() -> logic::Keyword {
    keywords::fear::r702_36b_fear()
}

#[must_use]
pub fn intimidate() -> logic::Keyword {
    keywords::intimidate::r702_13b_intimidate()
}

#[must_use]
pub fn reach() -> logic::Keyword {
    keywords::reach::r702_17b_reach()
}

#[must_use]
pub fn vigilance() -> logic::Keyword {
    keywords::vigilance::r702_20a_vigilance()
}

#[must_use]
pub fn defender() -> logic::Keyword {
    keywords::defender::r702_3a_defender()
}

#[must_use]
pub fn haste() -> logic::Keyword {
    keywords::haste::r702_10a_haste()
}

#[must_use]
pub fn hexproof() -> logic::Keyword {
    keywords::hexproof::r702_11b_hexproof()
}

#[must_use]
pub fn shroud() -> logic::Keyword {
    keywords::shroud::r702_18a_r702_18b_shroud()
}

#[must_use]
pub fn shadow() -> logic::Keyword {
    keywords::shadow::r702_28a_r702_28b_r702_28c_shadow()
}

#[must_use]
pub fn first_strike() -> logic::Keyword {
    keywords::first_strike::r702_7b_first_strike()
}

#[must_use]
pub fn flash() -> logic::Keyword {
    keywords::flash::r702_8a_r702_8b_flash()
}

#[must_use]
pub fn double_strike() -> logic::Keyword {
    keywords::double_strike::r702_4b_double_strike()
}

#[must_use]
pub fn infect() -> logic::Keyword {
    keywords::infect::r702_90b_infect()
}

#[must_use]
pub fn wither() -> logic::Keyword {
    keywords::wither::r702_80a_r702_80b_wither()
}
