use crate::prelude::*;
pub const TRAGIC_SLIP: testing::ReferenceCard = testing::ReferenceCard {
    name: "Tragic Slip",
    definition: || {
        cards::instant("Tragic Slip", cost![B]).spell(logic::Effect {
            kind: terms::EffectKind::Conditional {
                when: happened(creature().provided(DIE)).within(THIS_TURN).into(),
                then: Box::new(get(pt!(-13, -13)).until_end_of_turn().kind),
                otherwise: Box::new(get(pt!(-1, -1)).until_end_of_turn().kind),
            },
            target: Some(target(1, creature())),
            duration: terms::Duration::UntilEndOfTurn,
            follow_ups: [None, None, None, None],
            then: None,
            affected: None,
            may: None,
            object: None,
        })
    },
};
// no test_usage necessary
