use crate::prelude::*;
pub const GRYFF_RIDER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gryff Rider",
    definition: || {
        card! {
            cards::creature("Gryff Rider", cost![2, W], pt!(2, 1))
                .subtype(HUMAN)
                .subtype(KNIGHT);
            flying(),
            training(),
        }
    },
};
// no test_usage necessary
