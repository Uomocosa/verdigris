use crate::prelude::*;
pub const ENDLESS_ONE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Endless One",
    definition: || cards::creature("Endless One", cost![X], pt!(0, 0)),
};
// no test_usage necessary
