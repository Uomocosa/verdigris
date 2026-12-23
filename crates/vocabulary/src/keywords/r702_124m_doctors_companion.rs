use crate::prelude::*;

/// 702.124m
///
/// “Doctor’s companion” means “You may designate two legendary creature cards as your
/// commander rather than one if one of them is this card and the other is a legendary Time Lord
/// Doctor creature card that has no other creature types.”
///
/// # Notes
///
/// Deck construction only: this engine has no deck-construction phase — a `MockGame` setup placing
/// two cards in the command zone (`commanders`) is the designation, and each card’s partner ability
/// gates which pairs are legal there. The keyword carries no in-game ability.
#[must_use]
pub fn doctors_companion() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.124/doctors-companion");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::doctors_companion;

    #[test]
    fn doctors_companion_ability_matches_its_definition() {
        assert_eq!(
            doctors_companion().id,
            terms::KeywordId("702.124/doctors-companion")
        );
        assert_eq!(
            doctors_companion().abilities(),
            Vec::<terms::Modification>::new()
        );
    }
}
