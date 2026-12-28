use crate::prelude::*;

pub const INFORMATION_BOOTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Information Booth",
    definition: || {
        card! {
            logic::CardDefinition::from_artifact("Information Booth", cost![])
                .subtype(ATTRACTION)
                .lit_up([2, 6]);
            visit(draw(1)),
        }
    },
};
// no test_usage necessary
