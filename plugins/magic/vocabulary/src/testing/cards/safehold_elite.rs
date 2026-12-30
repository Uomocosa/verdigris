use crate::prelude::*;
pub const SAFEHOLD_ELITE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Safehold Elite",
    definition: || {
        card! {
            cards::creature("Safehold Elite", cost![1, G], pt!(2, 2))
                .subtype(ELF)
                .subtype(SCOUT);
            persist(),
        }
    },
};
// no test_usage necessary
