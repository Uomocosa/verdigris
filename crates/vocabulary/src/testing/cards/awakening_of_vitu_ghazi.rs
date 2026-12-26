use crate::prelude::*;

pub const AWAKENING_OF_VITU_GHAZI: testing::ReferenceCard = testing::ReferenceCard {
    name: "Awakening of Vitu-Ghazi",
    definition: || {
        let land = target(1, land() & controlled_by(YOU));
        let counters = logic::Lasting::from(put_counters(9 * PLUS_ONE_PLUS_ONE).to(land.clone()))
            .until_end_of_game();
        let becomes = land
            .clone()
            .becomes(terms::Supertype::Legendary & ELEMENTAL & CREATURE)
            .until_end_of_game();
        let base = land.clone().base_pt(pt!(0, 0)).until_end_of_game();
        let haste = land.gain(haste()).until_end_of_game();
        cards::instant("Awakening of Vitu-Ghazi", cost![3, G, G])
            .spell(counters & becomes & base & haste)
    },
};
// no test_usage necessary
