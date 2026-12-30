use crate::prelude::*;
pub const DEGLAMER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Deglamer",
    definition: || {
        cards::instant("Deglamer", cost![1, G])
            .spell(shuffle(target(1, artifact() | enchantment())).into(LIBRARY.of(OWNER)))
    },
};
// no test_usage necessary
