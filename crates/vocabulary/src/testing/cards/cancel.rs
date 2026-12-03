use crate::prelude::*;
pub const CANCEL: testing::ReferenceCard = testing::ReferenceCard {
    name: "Cancel",
    definition: || cards::instant("Cancel", cost![1, U, U]).spell(counter(target(1, spell()))),
};
// no test_usage necessary
