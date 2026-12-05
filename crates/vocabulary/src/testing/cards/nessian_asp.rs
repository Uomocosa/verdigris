use crate::prelude::*;
pub const NESSIAN_ASP: testing::ReferenceCard = testing::ReferenceCard {
    name: "Nessian Asp",
    definition: || {
        card! {
            cards::creature("Nessian Asp", cost![4, G], pt!(4, 5)).subtype(SNAKE);
            reach(),
            activated(cost![6, G], monstrosity(4)),
        }
    },
};
// no test_usage necessary
