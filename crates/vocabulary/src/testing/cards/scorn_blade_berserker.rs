use crate::prelude::*;
pub const SCORN_BLADE_BERSERKER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Scorn-Blade Berserker",
    definition: || {
        card! {
            cards::creature("Scorn-Blade Berserker", cost![B], pt!(0, 1)).subtype(HUMAN).subtype(BERSERKER);
            backup(1),
            activated(cost![1] & sacrifice_this(), draw(1)),
        }
    },
};
// no test_usage necessary
