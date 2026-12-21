use crate::prelude::*;

/// 702.78a
///
/// Conspire is a keyword that represents two abilities. The first is a static ability that
/// functions while the spell with conspire is on the stack. The second is a triggered ability
/// that functions while the spell with conspire is on the stack. “Conspire” means “As an
/// additional cost to cast this spell, you may tap two untapped creatures you control that
/// each share a color with it” and “When you cast this spell, if its conspire cost was paid,
/// copy it. If the spell has any targets, you may choose new targets for the copy.” Paying a
/// spell’s conspire cost follows the rules for paying additional costs in rules 601.2b and
/// 601.2f–h.
///
/// # Restates
///
/// 702.78b If a spell has multiple instances of conspire, each is paid separately and triggers
/// based on its own payment, not any other instance of conspire.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AdditionalCost`) with one
/// `terms::CastCostPart::Tap` part: the engine adds “you control” and “untapped” (701.26a)
/// when it asks (`r601_2e_legality`). THIS resolves to the spell on the stack, so “share a
/// color with it” is 105.1–105.2: each creature’s current colours against the spell’s current
/// colours. The triggered ability is the replicate shape: an intervening-if (603.4) on the
/// paid marker, copying once (707.10); 707.10c machinery chooses new targets. A copy is not
/// cast, so it makes no further copies. Deviation: multiple instances of conspire share this
/// one keyword id, so each instance’s trigger reads the total payments for conspire
/// (702.78b, under `# Restates` above) instead of only its own, as squad and replicate.
#[must_use]
pub fn conspire() -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost {
            id: ID,
            mana: logic::Cost::default(),
            parts: vec![terms::CastCostPart::tap_exactly(
                2,
                creature() & sharing_a_color_with(THIS),
            )],
            when: terms::AdditionalCostWhen::Announced,
            repeatable: false,
        },
        |_additional_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.78a/conspire");

fn abilities() -> Vec<terms::Modification> {
    modifications![when(
        THIS.provided(CAST).if_(logic::Condition::PaidAdditionalCost(ID).of(THIS)),
        |_| copy_spell(terms::SpellCopyCount::Once)
    )]
}
