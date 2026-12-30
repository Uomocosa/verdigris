use crate::prelude::*;
pub const AINOK_SURVIVALIST: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ainok Survivalist",
    definition: || {
        card! {
            cards::creature("Ainok Survivalist", cost![1, G], pt!(2, 1))
                .subtype(terms::SubtypeId("205.3m/dog"))
                .subtype(SHAMAN);
            megamorph(cost![1, G]),
            when(
                THIS.provided(TURN_FACE_UP),
                |_| destroy(target(
                    1,
                    (artifact() | enchantment()) & controlled_by(OPPONENT)
                )),
            ),
        }
    },
};
// no test_usage necessary
