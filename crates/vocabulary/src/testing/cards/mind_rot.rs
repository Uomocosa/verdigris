use crate::prelude::*;
pub const MIND_ROT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Mind Rot",
    definition: || cards::sorcery("Mind Rot", cost![2, B]).spell(target(1, PLAYER).discard(2)),
};
// no test_usage necessary
