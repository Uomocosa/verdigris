use crate::prelude;
use crate::testing;

pub const KNIGHT_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Knight Token",
    definition: || {
        prelude::card! {
            prelude::cards::token([prelude::WHITE]).creature(prelude::pt!(2, 2)).subtype(prelude::KNIGHT);
            prelude::at(
                prelude::TypedTrigger::beginning_of_next_cleanup(),
                |_| prelude::exile(prelude::THIS),
            ),
        }
    },
};
// no test_usage necessary
