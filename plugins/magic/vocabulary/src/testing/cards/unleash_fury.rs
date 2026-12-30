use crate::prelude::*;
pub const UNLEASH_FURY: testing::ReferenceCard = testing::ReferenceCard {
    name: "Unleash Fury",
    definition: || {
        cards::instant("Unleash Fury", cost![1, R]).spell(double_power(target(1, creature())))
    },
};
// no test_usage necessary
