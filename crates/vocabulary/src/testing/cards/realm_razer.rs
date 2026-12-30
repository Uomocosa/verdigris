use crate::prelude::*;
pub const REALM_RAZER: testing::ReferenceCard = testing::ReferenceCard {
    name: "Realm Razer",
    definition: || {
        card! {
            cards::creature("Realm Razer", cost![3, R, G, W], pt!(4, 2))
                .subtype(BEAST);
            whenever(THIS.provided(ENTER), |_| each(land()).exile()),
            whenever(THIS.provided(LEAVE_THE_BATTLEFIELD), |_| {
                put(cards_exiled_with(THIS))
                    .from(EXILE)
                    .tapped()
                    .into(BATTLEFIELD.under(OWNER))
            }),
        }
    },
};
// no test_usage necessary
