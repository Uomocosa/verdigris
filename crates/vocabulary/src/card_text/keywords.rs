use crate::effects;
use crate::keywords;
use crate::terms;

#[must_use]
pub fn enchant(filter: effects::Filter) -> terms::Keyword {
    keywords::enchant::r702_5a_enchant(filter)
}

#[must_use]
pub fn indestructible() -> terms::Keyword {
    keywords::indestructible::r702_12b_indestructible()
}

#[must_use]
pub fn deathtouch() -> terms::Keyword {
    keywords::deathtouch::r702_2c_deathtouch()
}

#[must_use]
pub fn lifelink() -> terms::Keyword {
    keywords::lifelink::r702_15b_lifelink()
}

#[must_use]
pub fn trample() -> terms::Keyword {
    keywords::trample::r702_19b_r702_19d_trample()
}

#[must_use]
pub fn flying() -> terms::Keyword {
    keywords::flying::r702_9b_flying()
}

#[must_use]
pub fn reach() -> terms::Keyword {
    keywords::reach::r702_17b_reach()
}

#[must_use]
pub fn vigilance() -> terms::Keyword {
    keywords::vigilance::r702_20a_vigilance()
}

#[must_use]
pub fn defender() -> terms::Keyword {
    keywords::defender::r702_3a_defender()
}

#[must_use]
pub fn haste() -> terms::Keyword {
    keywords::haste::r702_10a_haste()
}

#[must_use]
pub fn hexproof() -> terms::Keyword {
    keywords::hexproof::r702_11b_hexproof()
}

#[must_use]
pub fn shroud() -> terms::Keyword {
    keywords::shroud::r702_18a_r702_18b_shroud()
}

#[must_use]
pub fn shadow() -> terms::Keyword {
    keywords::shadow::r702_28a_r702_28b_r702_28c_shadow()
}

#[must_use]
pub fn first_strike() -> terms::Keyword {
    keywords::first_strike::r702_7b_first_strike()
}

#[must_use]
pub fn flash() -> terms::Keyword {
    keywords::flash::r702_8a_r702_8b_flash()
}

#[must_use]
pub fn double_strike() -> terms::Keyword {
    keywords::double_strike::r702_4b_double_strike()
}

#[must_use]
pub fn infect() -> terms::Keyword {
    keywords::infect::r702_90b_infect()
}

#[must_use]
pub fn wither() -> terms::Keyword {
    keywords::wither::r702_80a_r702_80b_wither()
}
