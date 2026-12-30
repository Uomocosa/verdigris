use crate::prelude::*;
pub const CAPRICHROME: testing::ReferenceCard = testing::ReferenceCard {
    name: "Caprichrome",
    definition: || {
        card! {
            cards::artifact_creature("Caprichrome", cost![3, W], pt!(2, 2)).subtype(GOAT);
            flash(),
            vigilance(),
            devour_quality(1, artifact()),
        }
    },
};
// no test_usage necessary
