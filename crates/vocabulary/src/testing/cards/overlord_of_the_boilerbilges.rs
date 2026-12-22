use crate::prelude::*;

pub const OVERLORD_OF_THE_BOILERBILGES: testing::ReferenceCard = testing::ReferenceCard {
    name: "Overlord of the Boilerbilges",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Overlord of the Boilerbilges", cost![4, R, R])
                .supertype(terms::Supertype::Legendary)
                .creature(pt!(5, 5))
                .subtype(AVATAR)
                .subtype(HORROR);
            impending(4, cost![2, R, R]),
            whenever(THIS.provided(ENTER | ATTACK), |_| {
                THIS.deal(damage(4)).to(target(1, any_target()))
            }),
        }
    },
};
// no test_usage necessary
