use crate::testing::prelude::*;
use vocabulary::logic::Event;

pub const TEST_NEVER_BURIED: Card = Card {
    name: TestCardName("Test Never Buried"),
    definition: || {
        card! {
            cards::creature("Test Never Buried", cost![1, G], pt!(2, 2));
            Replacement::Rule(Box::new(RuleChange {
                target: Target::event::<PutIntoGraveyard>(),
                change: Change::Instead {
                    holder: PutIntoGraveyard::OBJECT.into(),
                    when: Condition::from(PUT_INTO_GRAVEYARD).of(PutIntoGraveyard::HOLDER),
                    then: Then::Effects(Vec::new()),
                },
            })),
        }
    },
};
