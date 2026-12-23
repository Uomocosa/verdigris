use crate::prelude::*;

/// 702.124h
///
/// “Partner” means “You may designate two legendary creature cards as your commander
/// rather than one if each of them has partner.”
///
/// # Notes
///
/// Deck construction only: this engine has no deck-construction phase — a `MockGame` setup placing
/// two cards in the command zone (`commanders`) is the designation, and each card’s partner ability
/// gates which pairs are legal there. The keyword carries no in-game ability.
#[must_use]
pub fn partner() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.124/partner");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::partner;

    #[test]
    fn partner_ability_matches_its_definition() {
        assert_eq!(partner().id, terms::KeywordId("702.124/partner"));
        assert_eq!(partner().abilities(), Vec::<terms::Modification>::new());
    }
}
