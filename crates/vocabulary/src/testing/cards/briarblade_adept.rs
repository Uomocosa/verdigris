use crate::prelude::*;

pub const BRIARBLADE_ADEPT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Briarblade Adept",
    definition: || {
        card! {
            cards::creature("Briarblade Adept", cost![4, B], pt!(3, 4)).subtype(ELF).subtype(ASSASSIN);

            whenever(THIS.provided(ATTACK), |_| target(1, creature() & controlled_by(OPPONENT))
                .get(pt!(-1, -1))
                .until_end_of_turn()),
            encore(cost![3, B]),
        }
    },
};
// no test_usage necessary
