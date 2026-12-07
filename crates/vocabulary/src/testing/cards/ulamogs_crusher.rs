use crate::prelude::*;
pub const ULAMOGS_CRUSHER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ulamog's Crusher",
    definition: || {
        card! {
            cards::creature("Ulamog's Crusher", cost![8], pt!(8, 8)).subtype(ELDRAZI);
            annihilator(2),
            this().must_attack(),
        }
    },
};
// no test_usage necessary
