use crate::prelude::*;
pub const BANISHING_STROKE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Banishing Stroke",
    definition: || {
        cards::instant("Banishing Stroke", cost![5, W])
            .spell(
                put(target(1, artifact() | creature() | enchantment()))
                    .on_bottom_of(LIBRARY.of(OWNER)),
            )
            .keyword(miracle(cost![W]))
    },
};
// no test_usage necessary
