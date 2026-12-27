use crate::prelude;

#[must_use]
pub fn food_token() -> prelude::logic::CardDefinition {
    prelude::card! {
        prelude::cards::token([]).artifact().subtype(prelude::FOOD);
        prelude::activated(
            prelude::pay(prelude::cost![2])
                & prelude::tap(prelude::THIS)
                & prelude::sacrifice(prelude::THIS),
            prelude::YOU.gain_life(3),
        ),
    }
}

// no test_usage necessary
