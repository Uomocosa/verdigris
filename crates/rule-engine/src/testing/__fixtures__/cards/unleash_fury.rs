use crate::testing::prelude::*;

pub const UNLEASH_FURY: Card = Card {
    name: TestCardName("Unleash Fury"),
    definition: || {
        cards::instant("Unleash Fury", cost![1, R]).spell(double_power(target(1, creature())))
    },
};
