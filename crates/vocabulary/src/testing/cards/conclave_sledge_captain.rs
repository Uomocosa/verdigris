use crate::prelude::*;
pub const CONCLAVE_SLEDGE_CAPTAIN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Conclave Sledge-Captain",
    definition: || {
        card! {
            cards::creature("Conclave Sledge-Captain", cost![5, G], pt!(4, 4)).subtype(ELEPHANT).subtype(SOLDIER);
            backup(1),
            backup(1),
            backup(1),
            trample(),
            whenever(
                THIS.provided(DEAL_COMBAT_DAMAGE & recipient().is_a(player())),
                |dealt| put_counters(damage_amount() * PLUS_ONE_PLUS_ONE).on(dealt.source()),
            ),
        }
    },
};
// no test_usage necessary
