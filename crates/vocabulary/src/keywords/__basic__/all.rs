use crate::keywords;

pub const ALL: &[fn() -> keywords::Keyword] = &[
    keywords::deathtouch,
    keywords::defender,
    keywords::double_strike,
    keywords::first_strike,
    keywords::flash,
    keywords::flying,
    keywords::haste,
    keywords::hexproof,
    keywords::indestructible,
    keywords::infect,
    keywords::lifelink,
    keywords::reach,
    keywords::shadow,
    keywords::shroud,
    keywords::trample,
    keywords::vigilance,
    keywords::wither,
];
