use crate::prelude::*;

/// 702.124j
///
/// “Friends forever” means “You may designate two legendary creature cards as your
/// commander rather than one if each of them has friends forever.”
///
/// # Notes
///
/// Deck construction only: this engine has no deck-construction phase — a `MockGame` setup placing
/// two cards in the command zone (`commanders`) is the designation, and each card’s partner ability
/// gates which pairs are legal there. The keyword carries no in-game ability.
#[must_use]
pub fn friends_forever() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.124/friends-forever");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::friends_forever;

    #[test]
    fn friends_forever_ability_matches_its_definition() {
        assert_eq!(
            friends_forever().id,
            terms::KeywordId("702.124/friends-forever")
        );
        assert_eq!(
            friends_forever().abilities(),
            Vec::<terms::Modification>::new()
        );
    }
}
