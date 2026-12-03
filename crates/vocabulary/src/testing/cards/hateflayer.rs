use crate::prelude::*;
pub const HATEFLAYER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Hateflayer",
    definition: || {
        card! {
            cards::creature("Hateflayer", cost![5, R, R], pt!(5, 5)).subtype(ELEMENTAL);
            wither(),
            activated(
                cost![2, R] & untap(),
                THIS.deals(damage(power().of(THIS))).to(target(1, any_target())),
            ),
        }
    },
};
// no test_usage necessary
