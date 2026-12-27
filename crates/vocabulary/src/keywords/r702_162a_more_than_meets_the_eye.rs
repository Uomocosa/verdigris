use crate::prelude::*;

/// 702.162a
///
/// More Than Meets the Eye represents a static ability that functions in any zone from which the
/// spell may be cast. “More Than Meets the Eye [cost]” means “You may cast this card converted by
/// paying [cost] rather than its mana cost.” Casting a spell using its More Than Meets the Eye
/// ability follows the rules for paying alternative costs (see 601.2b and 601.2f–h). See rule
/// 701.28, “Convert.”
///
/// # Notes
///
/// The cost is written on the permission: `THIS.may_be_cast()` names no zone — it gives
/// no zone permission, only “any zone from which the spell may be cast” — and
/// `.converted().by(pay(mana).rather_than(MANA_COST))` says the back face on the
/// alternative cost itself (712.8c), from the cost's own zone (the caster's hand, the
/// zone a spell may ordinarily be cast from), read at cast time;
/// `CastForm::for_alternative_cost` reads it there, never from this keyword's id.
/// Casting with it is
/// `CastForm::BackFace`: the considered definition is the card turned back face up (712.8c),
/// the spell is put on the stack back face up (712.11a), and a resolving permanent spell
/// enters with its back face up (712.13). 712.8c states: “if an effect allows a player to cast
/// a nonmodal double-faced card “transformed” or “converted,” the resulting spell will have its
/// back face up and have only the characteristics of its back face.”
///
/// Not modelled: 702.162a's “functions in any zone from which the spell may be cast” beyond
/// the hand. A spell another effect allows casting from a non-hand zone cannot yet use this
/// cost there; no card in the pool needs it. The test card (Cyclonus) also omits its printed
/// connive, convert and extra-beginning-phase abilities, which no existing block models; the
/// keyword itself is complete for ordinary casting from hand.
#[keyword(ID)]
pub fn more_than_meets_the_eye(mana: logic::Cost) -> logic::Keyword {
    THIS.may_be_cast().converted().by(pay(mana).rather_than(MANA_COST))
}

pub const ID: terms::KeywordId = terms::KeywordId("702.162a/more-than-meets-the-eye");

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::more_than_meets_the_eye;

    #[test]
    fn test_usage() {
        let cost = logic::Cost {
            generic: 5,
            blue: 1,
            black: 1,
            ..logic::Cost::default()
        };
        let keyword = more_than_meets_the_eye(cost);
        assert_eq!(
            keyword.id,
            terms::KeywordId("702.162a/more-than-meets-the-eye")
        );
        assert_eq!(
            keyword.alternative_cost(),
            Some(terms::AlternativeCost {
                form: terms::CastFormKind::Converted,
                ..terms::AlternativeCost::mana_only(
                    terms::KeywordId("702.162a/more-than-meets-the-eye"),
                    cost,
                    terms::ZoneName::Hand,
                )
            }),
            "702.162a: the converted cost is paid rather than the mana cost, from hand, \
             and says converted on the cost"
        );
        assert_eq!(keyword.abilities().len(), 1);
    }
}
