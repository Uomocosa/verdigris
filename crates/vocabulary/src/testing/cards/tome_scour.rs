use crate::prelude::*;
pub const TOME_SCOUR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tome Scour",
    definition: || cards::sorcery("Tome Scour", cost![U]).spell(target(1, PLAYER).mill(5)),
};
// no test_usage necessary
