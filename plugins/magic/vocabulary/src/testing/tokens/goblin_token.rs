use crate::prelude;
use crate::testing;

pub const GOBLIN_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Goblin Token",
    definition: || {
        prelude::cards::token([prelude::RED]).creature(prelude::pt!(1, 1)).subtype(prelude::GOBLIN)
    },
};
// no test_usage necessary
