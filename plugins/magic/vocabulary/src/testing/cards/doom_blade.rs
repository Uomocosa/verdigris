use crate::prelude::*;
pub const DOOM_BLADE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Doom Blade",
    definition: || {
        cards::instant("Doom Blade", cost![1, B]).spell(destroy(target(1, creature() & !black())))
    },
};
// no test_usage necessary
