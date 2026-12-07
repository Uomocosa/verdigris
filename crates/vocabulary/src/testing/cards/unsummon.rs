use crate::prelude::*;
pub const UNSUMMON: testing::ReferenceCard = testing::ReferenceCard {
    name: "Unsummon",
    definition: || {
        cards::instant("Unsummon", cost![U]).spell(put(target(1, creature())).into(HAND.of(OWNER)))
    },
};
// no test_usage necessary
