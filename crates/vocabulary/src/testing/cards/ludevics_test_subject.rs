use crate::prelude::*;

pub const LUDEVICS_TEST_SUBJECT: testing::ReferenceCard = testing::ReferenceCard {
    name: "Ludevic's Test Subject",
    definition: || {
        let five_or_more = counters(HATCHLING).of(THIS).is(at_least(5));
        let nothing = logic::Effect::from_kind(terms::EffectKind::Nothing);
        let put_a_counter = put_counters(1 * HATCHLING).on(THIS);
        let then_if_five_or_more = remove_counters(HATCHLING, counters_of(HATCHLING, THIS))
            .object_from(THIS)
            .if_(five_or_more.clone())
            .otherwise(nothing.clone())
            & transform(THIS).if_(five_or_more).otherwise(nothing);
        let put_then_if = put_a_counter.then(|_| then_if_five_or_more);
        cards::double_faced(
            logic::DoubleFacedKind::Nonmodal,
            card! {
                cards::creature("Ludevic's Test Subject", cost![1, U], pt!(0, 3))
                    .subtype(terms::SubtypeId("205.3m/lizard"))
                    .subtype(terms::SubtypeId("205.3m/egg"));
                defender(),
                activated(cost![1, U], put_then_if),
            },
            card! {
                cards::creature("Ludevic's Abomination", cost![], pt!(13, 13))
                    .subtype(terms::SubtypeId("205.3m/lizard"))
                    .subtype(HORROR);
                trample(),
            },
        )
    },
};
// no test_usage necessary
