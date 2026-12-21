use crate::prelude::*;

pub const TAVERN_RUFFIAN: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tavern Ruffian",
    definition: || {
        cards::double_faced(
            logic::DoubleFacedKind::Nonmodal,
            card! {
                cards::creature("Tavern Ruffian", cost![3, R], pt!(2, 5))
                    .subtype(HUMAN)
                    .subtype(WARRIOR)
                    .subtype(WEREWOLF);
                daybound(),
            },
            card! {
                cards::creature("Tavern Smasher", cost![], pt!(6, 5)).subtype(WEREWOLF);
                nightbound(),
            },
        )
    },
};
// no test_usage necessary
