use crate::prelude::*;

pub const GEMRAZER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Gemrazer",
    definition: || {
        card! {
            cards::creature("Gemrazer", cost![3, G], pt!(4, 4)).subtype(BEAST);
            mutate(cost![1, G, G]),
            reach(),
            trample(),
            whenever(
                THIS.provided(MUTATES),
                |_| destroy(target(
                    1,
                    (artifact() | enchantment()) & controlled_by(OPPONENT)
                )),
            ),
        }
    },
};
// no test_usage necessary
