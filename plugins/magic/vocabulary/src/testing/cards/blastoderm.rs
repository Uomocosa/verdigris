use crate::prelude::*;
pub const BLASTODERM: testing::ReferenceCard = testing::ReferenceCard {
    name: "Blastoderm",
    definition: || {
        card! {
            cards::creature("Blastoderm", cost![2, G, G], pt!(5, 5))
                .subtype(BEAST);
            shroud(),
            fading(3),
        }
    },
};
// no test_usage necessary
