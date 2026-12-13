use crate::prelude::*;
pub const MARCHESAS_EMISSARY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Marchesa's Emissary",
    definition: || {
        card! {
            cards::creature("Marchesa's Emissary", cost![3, U], pt!(2, 2))
                .subtype(HUMAN)
                .subtype(ROGUE);
            hexproof(),
            dethrone(),
        }
    },
};
// no test_usage necessary
