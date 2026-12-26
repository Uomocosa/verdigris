use crate::prelude::*;

pub const INFORMATION_BOOTH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Information Booth",
    definition: || {
        card! {
            logic::CardDefinition::from_artifact("Information Booth", cost![]).subtype(ATTRACTION);
            visit(vec![2, 6], draw(1)),
        }
    },
};
// no test_usage necessary
