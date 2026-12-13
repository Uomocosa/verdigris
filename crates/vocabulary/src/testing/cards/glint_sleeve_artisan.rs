use crate::prelude::*;
pub const GLINT_SLEEVE_ARTISAN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Glint-Sleeve Artisan",
    definition: || {
        card! {
            cards::creature("Glint-Sleeve Artisan", cost![2, W], pt!(2, 2))
                .subtype(DWARF)
                .subtype(ARTIFICER);
            fabricate(1),
        }
    },
};
// no test_usage necessary
