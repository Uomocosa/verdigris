use crate::prelude;
use crate::testing;

pub const CENTAUR_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Centaur Token",
    definition: || {
        prelude::card! {
            prelude::cards::token([prelude::GREEN])
                .creature(prelude::pt!(3, 3))
                .subtype(prelude::CENTAUR);
        }
    },
};
// no test_usage necessary
