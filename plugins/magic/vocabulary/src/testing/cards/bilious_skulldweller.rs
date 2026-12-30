use crate::prelude::*;
pub const BILIOUS_SKULLDWELLER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Bilious Skulldweller",
    definition: || {
        card! {
            cards::creature("Bilious Skulldweller", cost![B], pt!(1, 1))
                .subtype(PHYREXIAN)
                .subtype(INSECT);
            deathtouch(),
            toxic(1),
        }
    },
};
// no test_usage necessary
