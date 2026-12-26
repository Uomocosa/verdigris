use crate::prelude::*;

/// 702.96a
///
/// Overload is a keyword that represents two static abilities that function while the spell with
/// overload is on the stack. Overload [cost] means “You may choose to pay [cost] rather than pay
/// this spell’s mana cost” and “If you chose to pay this spell’s overload cost, change its text by
/// replacing all instances of the word ‘target’ with the word ‘each.’” Casting a spell using its
/// overload ability follows the rules for paying alternative costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.96b If a player chooses to pay the overload cost of a spell, that spell won’t require any
/// targets. It may affect objects that couldn’t be chosen as legal targets if the spell were cast
/// without its overload cost being paid.
///
/// 702.96c Overload’s second ability creates a text-changing effect. See rule 612, “Text-Changing
/// Effects.”
///
/// # Notes
///
/// The cost is an ability of the spell (`YOU.may(pay(mana)).rather_than(MANA_COST)`,
/// from the caster's hand): its mana part locks in at 601.2f like any mana cost. The
/// second static ability is the
/// text-changing effect below (`if_(cost(ID).was_paid()).change_text(..)`, 702.96c, rule 612):
/// while the spell is on the stack cast for its overload
/// cost, its considered definition (`terms::CastForm::considered_definition`, 601.3e) has every
/// “target” in its spell ability rewritten to “each” (`EffectKind::Each` over the target's
/// filter), so the spell requires no targets (702.96b) and its resolution applies the instruction
/// to every object the filter names at resolution, hexproof and protection included (115.10a).
/// The printed definition is never changed.
///
/// Not covered: a target-dependent follow-up instruction after a targeted head instruction
/// (“Destroy target creature. It gains flying.” becoming “…each creature. It gains flying.”):
/// in an `Each` the follow-up kinds run once, not per affected object, so the follow-up would
/// not apply to each object. No card in the pool overloads that way today (grep test cards for
/// `overload`: only Cyclonic Rift, a single instruction).
#[keyword(ID)]
pub fn overload(mana: logic::Cost) -> logic::Keyword {
    YOU.may(pay(mana)).rather_than(MANA_COST);
    if_(cost(ID).was_paid()).change_text(replace_all(TARGET).with(EACH))
}

pub const ID: terms::KeywordId = terms::KeywordId("702.96a/overload");

/// “If you chose to pay this spell’s overload cost” (702.96a), read off this spell's paid marker.
#[must_use]
pub fn was_overloaded() -> logic::Condition {
    cost(ID).was_paid()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage() {
        let keyword = overload(cost![6, U]);
        assert_eq!(keyword.id, ID);
        assert_eq!(
            keyword.alternative_cost(),
            Some(terms::AlternativeCost::mana_only(
                ID,
                cost![6, U],
                terms::ZoneName::Hand
            ))
        );
        assert_eq!(
            keyword.abilities(),
            vec![
                terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(
                    Box::new(terms::AlternativeCost::mana_only(
                        ID,
                        cost![6, U],
                        terms::ZoneName::Hand
                    )),
                ))),
                if_(cost(ID).was_paid()).change_text(replace_all(TARGET).with(EACH)),
            ]
        );
        assert_eq!(
            if_(cost(ID).was_paid()).change_text(replace_all(TARGET).with(EACH)),
            cost(ID).was_paid().change_text(TextChangeKind::ReplaceAllTargetWithEach)
        );
        let card = cards::instant("Cyclonic Rift", cost![1, U]).keyword(keyword);
        assert_eq!(
            card.alternative_cast_cost_from(terms::ZoneName::Hand),
            Some(terms::AlternativeCost::mana_only(
                ID,
                cost![6, U],
                terms::ZoneName::Hand
            ))
        );
        assert_eq!(was_overloaded(), cost(ID).was_paid());
    }
}
