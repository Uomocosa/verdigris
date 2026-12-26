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
/// gates which pairs are legal there. No rule file reads this mark yet; the keyword
/// carries no in-game ability.
#[keyword("702.124/friends-forever")]
pub fn friends_forever() -> logic::Keyword {}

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
