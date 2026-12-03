use crate::prelude::*;
pub const BLESSED_WIND: testing::ReferenceCard = testing::ReferenceCard {
    name: "Blessed Wind",
    definition: || {
        cards::sorcery("Blessed Wind", cost![7, W, W])
            .spell(target(1, PLAYER).do_(set_life_total(20)))
    },
};
// no test_usage necessary
