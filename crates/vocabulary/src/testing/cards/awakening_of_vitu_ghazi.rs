use crate::prelude::*;

pub const AWAKENING_OF_VITU_GHAZI: testing::ReferenceCard = testing::ReferenceCard {
    name: "Awakening of Vitu-Ghazi",
    definition: || {
        let land = target(1, land() & controlled_by(YOU));
        cards::instant("Awakening of Vitu-Ghazi", cost![3, G, G]).spell(
            put_counters(9 * PLUS_ONE_PLUS_ONE).to(land.clone())
                & land.clone().becomes(LEGENDARY & ELEMENTAL & CREATURE).for_the_rest_of_the_game()
                & land.clone().base_pt(pt!(0, 0)).for_the_rest_of_the_game()
                & land.gain(haste()).for_the_rest_of_the_game(),
        )
    },
};
// no test_usage necessary
