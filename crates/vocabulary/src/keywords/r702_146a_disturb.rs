use crate::prelude::*;

/// 702.146a
///
/// Disturb is an ability found on the front face of some double-faced cards (see rule 712,
/// “Double-Faced Cards”). “Disturb [cost]” means “You may cast this card transformed from your
/// graveyard by paying [cost] rather than its mana cost.” See rule 712.8c.
///
/// # Notes
///
/// The cost is written on the permission: `THIS.may_be_cast_from(GRAVEYARD)`
/// `.transformed().by(pay(cost).rather_than(MANA_COST))` — `.transformed()` says the
/// back face on the alternative cost itself (712.8c), and `CastForm::for_alternative_cost`
/// reads it there, never from this keyword's id. The alternative cost (118.9) is the
/// permission to cast from the graveyard, read at cast time. Casting
/// with it is
/// `CastForm::BackFace`: the considered definition is the card turned back face up
/// (712.8c, “the resulting spell will have its back face up and have only the characteristics
/// of its back face”), the spell is put on the stack back face up (712.11a), and
/// `r608_3a_permanent_enters` enters it with `enters_face: Some(Back)` (702.146b, quoted
/// there).
///
/// 702.146b A resolving double-faced spell that was cast using its disturb ability enters the
/// battlefield with its back face up.
///
/// Copies are not modelled: a copy of a disturb spell cast this way becomes a token copy of
/// the back face (Scryfall ruling 2021-09-24, wotc), which no copied-spell path here carries
/// the cast form into. No card in the pool copies a disturb spell today (the copiers that
/// copy the spell that has them — storm, demonstrate, replicate, casualty, conspire — are on
/// no disturb card, and every copy-target-spell card copies only an instant or sorcery
/// spell), so there is no `MockGame` test for it. Modal double-faced cards (712.11b) likewise
/// have no fixture: only the nonmodal transformed cast of 712.8c is modelled.
#[keyword(ID)]
pub fn disturb(cost: logic::Mana) -> logic::Keyword {
    THIS.may_be_cast_from(GRAVEYARD).transformed().by(pay(cost).rather_than(MANA_COST))
}

pub const ID: terms::KeywordId = terms::KeywordId("702.146a/disturb");

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::disturb;

    #[test]
    fn test_usage() {
        let cost = logic::Mana {
            generic: 4,
            white: 2,
            ..logic::Mana::default()
        };
        let keyword = disturb(cost);
        assert_eq!(keyword.id, terms::KeywordId("702.146a/disturb"));
        assert_eq!(
            keyword.alternative_cost().map(|alternative| alternative.pay.mana),
            Some(cost),
            "702.146a: disturb [cost] is paid rather than the mana cost"
        );
        assert_eq!(
            keyword.alternative_cost().map(|alternative| alternative.from),
            Some(Some(terms::ZoneName::Graveyard)),
            "702.146a: cast transformed from your graveyard"
        );
        assert_eq!(
            keyword.alternative_cost().map(|alternative| alternative.form),
            Some(terms::CastFormKind::Transformed),
            "702.146a: the cost says transformed, so cast_form reads the back face from it"
        );
    }
}
