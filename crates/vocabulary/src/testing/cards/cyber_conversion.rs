use crate::prelude::*;
pub const CYBER_CONVERSION: testing::ReferenceCard = testing::ReferenceCard {
    name: "Cyber Conversion",
    definition: || {
        cards::instant("Cyber Conversion", cost![U, U]).spell(turn_face_down(
            target(1, creature()),
            face_down().artifact().subtype(CYBERMAN).pt(pt!(2, 2)),
        ))
    },
};
// no test_usage necessary
