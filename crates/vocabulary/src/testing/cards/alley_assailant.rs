use crate::prelude::*;
pub const ALLEY_ASSAILANT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Alley Assailant",
    definition: || {
        card! {
            cards::creature("Alley Assailant", cost![2, B], pt!(3, 3))
                .subtype(VAMPIRE)
                .subtype(ROGUE);
            statics::enter_tapped(),
            disguise(cost![4, B, B]),
            when(
                THIS.provided(TURN_FACE_UP),
                |_| target(1, player() & controlled_by(OPPONENT))
                    .lose_life(3)
                    .then(|_| YOU.gain_life(3)),
            ),
        }
    },
};
// no test_usage necessary
