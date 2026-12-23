use crate::prelude::*;
pub const JOURNEY_TO_NOWHERE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Journey to Nowhere",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Journey to Nowhere", cost![1, W]);
            whenever(THIS.provided(ENTER), |_| exile(target(1, creature()))),
            whenever(THIS.provided(LEAVE_THE_BATTLEFIELD), |_| {
                put(the_exiled_card()).from(ZoneName::Exile).into(BATTLEFIELD.under(OWNER))
            }),
        }
    },
};
// no test_usage necessary
