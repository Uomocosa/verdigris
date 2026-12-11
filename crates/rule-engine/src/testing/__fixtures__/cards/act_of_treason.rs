use crate::testing::prelude::*;

pub const ACT_OF_TREASON: Card = Card {
    name: TestCardName("Act of Treason"),
    definition: || {
        let victim = target(1, creature());
        cards::sorcery("Act of Treason", cost![2, R]).spell(
            gain_control_of(victim.clone()).until_end_of_turn()
                & victim.clone().untap()
                & victim.gain(haste()).until_end_of_turn(),
        )
    },
};
