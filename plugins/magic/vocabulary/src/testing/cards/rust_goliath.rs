use crate::prelude::*;

pub const RUST_GOLIATH: testing::ReferenceCard = testing::ReferenceCard {
    name: "Rust Goliath",
    definition: || {
        card! {
            cards::artifact_creature("Rust Goliath", cost![10], pt!(10, 10))
                .subtype(CONSTRUCT);
            prototype(cost![3, G, G], pt!(3, 5)),
            reach(),
            trample(),
        }
    },
};
// no test_usage necessary
