use crate::keywords;
use crate::prelude::*;

pub const MERROW_SKYSWIMMER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Merrow Skyswimmer",
    definition: || {
        card! {
            cards::creature(
                "Merrow Skyswimmer",
                cost![3].with_hybrid(terms::Color::White, terms::Color::Blue).with_hybrid(terms::Color::White, terms::Color::Blue),
                pt!(2, 2),
            )
            .subtype(terms::SubtypeId("205.3m/merfolk"))
            .subtype(SOLDIER);
            keywords::convoke(),
            keywords::flying(),
            keywords::vigilance(),
        }
    },
};
// no test_usage necessary
