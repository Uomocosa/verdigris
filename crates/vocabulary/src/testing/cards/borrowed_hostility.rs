use crate::keywords;
use crate::prelude::*;

pub const BORROWED_HOSTILITY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Borrowed Hostility",
    definition: || {
        cards::instant("Borrowed Hostility", cost![R])
            .keyword(keywords::escalate(cost![3], Vec::new()))
            .spell(choose_one_or_both([
                target(1, creature()).get(pt!(+3, +0)).until_end_of_turn(),
                target(1, creature()).gain(first_strike()).until_end_of_turn(),
            ]))
    },
};
// no test_usage necessary
