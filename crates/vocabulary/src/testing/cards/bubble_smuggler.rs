use crate::prelude::*;
pub const BUBBLE_SMUGGLER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Bubble Smuggler",
    definition: || {
        card! {
            cards::creature("Bubble Smuggler", cost![1, U], pt!(2, 1))
                .subtype(terms::SubtypeId("205.3m/octopus"))
                .subtype(terms::SubtypeId("205.3m/fish"));
            disguise(cost![5, U]),
            statics::as_turned_face_up(4 * PLUS_ONE_PLUS_ONE),
        }
    },
};
// no test_usage necessary
