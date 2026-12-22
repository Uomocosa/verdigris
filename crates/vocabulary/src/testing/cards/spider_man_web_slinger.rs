use crate::keywords;
use crate::prelude::*;
pub const SPIDER_MAN_WEB_SLINGER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Spider-Man, Web-Slinger",
    definition: || {
        card! {
            cards::creature("Spider-Man, Web-Slinger", cost![2, W], pt!(3, 3))
                .supertype(terms::Supertype::Legendary)
                .subtype(HUMAN)
                .subtype(HERO);
            keywords::web_slinging(cost![W]),
        }
    },
};
// no test_usage necessary
