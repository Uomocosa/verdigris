use crate::prelude::*;
pub const CATHEDRAL_OF_SERRA: testing::ReferenceCard = testing::ReferenceCard {
    name: "Cathedral of Serra",
    definition: || {
        card! {
            cards::land("Cathedral of Serra", []);
            all(
                creature() & white() & supertype(LEGENDARY) & controlled_by(YOU)
            )
            .gain(bands_with_other(creature() & supertype(LEGENDARY))),
        }
    },
};
// no test_usage necessary
