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
/// The cost is an ability of the spell (`Modification::CastingCost`) with one
/// `terms::CastCostPart::Tap` part, announced (601.2b): the engine adds “you control” and
/// “untapped” (701.26a) when it asks (`r601_2e_legality`). THIS resolves to the spell on the
/// stack, so “share a color with it” is 105.1–105.2: each creature’s current colours against
/// the spell’s current
/// colours. The triggered ability is the replicate shape: an intervening-if (603.4) on the
/// paid marker, copying once (707.10); 707.10c machinery chooses new targets. A copy is not
/// cast, so it makes no further copies. Each instance is paid and triggers based on only
/// its own payment (702.78b, under `# Restates` above): the instance is stamped onto the
/// cost and this ability's paid reads when the object's keyword list is expanded
/// (`Keyword::abilities_with_instance`), as squad (702.157b).
#[keyword("702.78a/conspire")]
pub fn conspire() -> logic::Keyword {
    additional_cost(ID).may(terms::CastCostPart::tap_exactly(
        2,
        creature() & sharing_a(COLOR).with(THIS),
    ));
    when(THIS.provided(CAST).if_(cost(ID).was_paid()), |_| copy(THIS))
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::conspire;

    #[test]
    fn test_usage() {
        let keyword = conspire();
        assert_eq!(keyword.id, terms::KeywordId("702.78a/conspire"));
        let additional = keyword.additional_cost().unwrap();
        assert_eq!(additional.id, terms::KeywordId("702.78a/conspire"));
        assert_eq!(additional.when, terms::AdditionalCostWhen::Announced);
        assert!(!additional.repeatable);
        assert_eq!(additional.parts.len(), 1);
    }
}
