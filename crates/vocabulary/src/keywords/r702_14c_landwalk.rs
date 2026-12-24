use crate::prelude::*;

/// 702.14c
///
/// A creature with landwalk can’t be blocked as long as the defending player controls at least one
/// land with the specified land type (as in “islandwalk”), with the specified type or supertype (as
/// in “artifact landwalk”), without the specified type or supertype (as in “nonbasic landwalk”), or
/// with both the specified type or supertype and the specified subtype (as in “snow swampwalk”).
/// (See rule 509, “Declare Blockers Step.”)
#[must_use]
pub fn landwalk(land: logic::Filter) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::LandwalkFilter(land), abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.14/landwalk");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.14c/blockers");

fn abilities(land: &terms::LandwalkFilter) -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(blocked())
            .as_long_as(&DEFENDING_PLAYER.control((**land).clone()))
            .per(BLOCKERS),
    ]
}

#[cfg(test)]
mod tests {
    use crate::SWAMP;
    use crate::card_text;
    use crate::terms;

    #[test]
    fn swampwalk_is_landwalk_over_swamps() {
        assert_eq!(
            card_text::swampwalk().id,
            terms::KeywordId("702.14/landwalk")
        );
        assert_eq!(
            card_text::swampwalk().params::<terms::LandwalkFilter>(),
            Some(&terms::LandwalkFilter(
                card_text::land() & card_text::subtype(SWAMP)
            ))
        );
    }
}
