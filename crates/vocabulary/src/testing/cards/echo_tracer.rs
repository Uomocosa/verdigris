use crate::prelude::*;
pub const ECHO_TRACER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Echo Tracer",
    definition: || {
        card! {
            cards::creature("Echo Tracer", cost![2, U], pt!(2, 2))
                .subtype(HUMAN)
                .subtype(WIZARD);
            morph(cost![2, U]),
            when(
                THIS.provided(TURN_FACE_UP),
                |_| put(target(1, creature())).into(HAND.of(OWNER)),
            ),
        }
    },
};
// no test_usage necessary
