use crate::testing::prelude::*;

pub const BURNOUT_BASHTRONAUT: Card = Card {
    name: TestCardName("Burnout Bashtronaut"),
    definition: || {
        card! {
            cards::creature("Burnout Bashtronaut", cost![R], pt!(1, 1))
                .subtype(magic_vocabulary::GOBLIN)
                .subtype(magic_vocabulary::WARRIOR);
            menace(),
            start_your_engines(),
            activated(cost![2], THIS.get(pt!(+1, +0)).until_end_of_turn()),
            max_speed(magic_vocabulary::logic::Ability::from(double_strike())),
        }
    },
};
