use crate::prelude::*;
pub const SNAKE_OF_THE_GOLDEN_GROVE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Snake of the Golden Grove",
    definition: || {
        card! {
            cards::creature("Snake of the Golden Grove", cost![4, G], pt!(4, 4)).subtype(SNAKE);
            tribute(3),
            when(
                THIS.provided(ENTER).if_(!THIS.is(crate::keywords::tribute::TRIBUTE_PAID)),
                |_| YOU.gain_life(4),
            ),
        }
    },
};
// no test_usage necessary
