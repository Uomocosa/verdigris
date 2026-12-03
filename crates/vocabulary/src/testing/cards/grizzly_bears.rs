use crate::prelude::*;
pub const GRIZZLY_BEARS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Grizzly Bears",
    definition: || cards::creature("Grizzly Bears", cost![1, G], pt!(2, 2)),
};
// no test_usage necessary
