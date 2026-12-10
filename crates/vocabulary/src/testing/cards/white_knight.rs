use crate::prelude::*;
pub const WHITE_KNIGHT: testing::ReferenceCard = testing::ReferenceCard {
    name: "White Knight",
    definition: || {
        card! {
            cards::creature("White Knight", cost![W, W], pt!(2, 2))
                .subtype(HUMAN)
                .subtype(KNIGHT);
            first_strike(),
            protection(black()),
        }
    },
};
// no test_usage necessary
