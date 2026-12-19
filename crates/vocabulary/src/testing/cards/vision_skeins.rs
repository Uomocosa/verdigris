use crate::prelude::*;
pub const VISION_SKEINS: testing::ReferenceCard = testing::ReferenceCard {
    name: "Vision Skeins",
    definition: || cards::instant("Vision Skeins", cost![1, U]).spell(each(PLAYER).draw(2)),
};
// no test_usage necessary
