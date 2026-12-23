use crate::prelude;
use crate::testing;

pub const FOOD_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Food Token",
    definition: || {
        prelude::card! {
            prelude::cards::token([]).artifact().subtype(prelude::FOOD);
            prelude::activated(
                (prelude::cost![2], prelude::tap_this(), prelude::sacrifice_this()),
                prelude::YOU.gain_life(3),
            ),
        }
    },
};
// no test_usage necessary
