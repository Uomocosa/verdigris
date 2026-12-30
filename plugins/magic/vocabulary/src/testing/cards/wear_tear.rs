use crate::prelude::*;

pub const WEAR_TEAR: testing::ReferenceCard = testing::ReferenceCard {
    name: "Wear",
    definition: || {
        cards::split(
            card! {
                cards::instant("Wear", cost![1, R])
                    .spell(destroy(target(1, artifact())));
                fuse(),
            },
            card! {
                cards::instant("Tear", cost![W])
                    .spell(destroy(target(1, enchantment())));
                fuse(),
            },
        )
    },
};
// no test_usage necessary
