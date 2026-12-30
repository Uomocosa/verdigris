use crate::prelude::*;
pub const DEMYSTIFY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Demystify",
    definition: || cards::instant("Demystify", cost![W]).spell(destroy(target(1, enchantment()))),
};
// no test_usage necessary
