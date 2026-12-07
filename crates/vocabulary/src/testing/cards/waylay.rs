use crate::prelude::*;
use crate::testing;

pub const WAYLAY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Waylay",
    definition: || {
        cards::instant("Waylay", cost![2, W])
            .spell(creates(3, testing::tokens::KNIGHT_TOKEN.definition))
    },
};
// no test_usage necessary
