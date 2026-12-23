use crate::prelude::*;

pub const DEADBEAT_ATTENDANT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Deadbeat Attendant",
    definition: || {
        card! {
            cards::creature("Deadbeat Attendant", cost![1, B], pt!(2, 2))
                .subtype(VAMPIRE)
                .subtype(terms::SubtypeId("205.3m/employee"));
            when(THIS.provided(ENTER), |_| open_attraction()),
        }
    },
};
// no test_usage necessary
