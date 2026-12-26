use crate::prelude::*;
pub const WATCHER_FOR_TOMORROW: testing::ReferenceCard = testing::ReferenceCard {
    name: "Watcher for Tomorrow",
    definition: || {
        card! {
            cards::creature("Watcher for Tomorrow", cost![1, U], pt!(2, 1))
                .subtype(HUMAN)
                .subtype(WIZARD);
            keywords::hideaway(4),
            statics::enter_tapped(),
            whenever(THIS.provided(LEAVE_THE_BATTLEFIELD), |_| {
                put(the_exiled_card()).from(EXILE).into(HAND.of(OWNER))
            }),
        }
    },
};
// no test_usage necessary
