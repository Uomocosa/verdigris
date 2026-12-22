use crate::prelude;
use crate::testing;

pub const FOOD_TOKEN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Food Token",
    definition: || {
        prelude::card! {
            prelude::cards::token([]).artifact().subtype(prelude::FOOD);
            prelude::activated(
                prelude::terms::ActivationCost {
                    mana: prelude::cost![2],
                    permanent: Some(prelude::tap_this()),
                    self_cost: Some(prelude::sacrifice_this()),
                    tap_others: None,
                    return_to_hand: None,
                    exile_materials: None,
                },
                prelude::YOU.gain_life(3),
            ),
        }
    },
};
// no test_usage necessary
