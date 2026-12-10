use crate::prelude::*;

pub const FLOW_OF_MAGGOTS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Flow of Maggots",
    definition: || {
        card! {
            cards::creature("Flow of Maggots", cost![2, B], pt!(2, 2)).subtype(INSECT);
            cumulative_upkeep(cost![1]),
            this().cant::<DeclareBlocker>(
                THIS.cant_be(blocked()).except_by(creature() & subtype(WALL)),
            ),
        }
    },
};
// no test_usage necessary
