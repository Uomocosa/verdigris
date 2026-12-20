use crate::prelude::*;
pub const JOURNEY_TO_NOWHERE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Journey to Nowhere",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Journey to Nowhere", cost![1, W]);
            whenever(THIS.provided(ENTER), |_| {
                exile(target(1, creature()))
                    .then(|created| linked(created.new_object(), THIS, EXILED))
            }),
            whenever(THIS.provided(LEAVE_THE_BATTLEFIELD), |_| {
                put(linked_objects(EXILED))
                    .from(ZoneName::Exile)
                    .into(BATTLEFIELD.under(owner_of_linked(EXILED)))
            }),
        }
    },
};
// no test_usage necessary
