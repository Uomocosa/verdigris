use crate::prelude::*;

/// 702.124k
///
/// “Choose a Background” means “You may designate two cards as your commander rather than
/// one if one of them is this card and the other is a legendary Background enchantment card.” You
/// can’t designate two cards as your commander if one has a “choose a Background” ability and the
/// other is not a legendary Background enchantment card, and legendary Background enchantment cards
/// can’t be your commander unless you have also designated a commander with “choose a Background.”
///
/// # Notes
///
/// Deck construction only: this engine has no deck-construction phase — a `MockGame` setup placing
/// two cards in the command zone (`commanders`) is the designation, and each card’s partner ability
/// gates which pairs are legal there. The keyword carries no in-game ability.
#[must_use]
pub fn choose_a_background() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.124/choose-a-background");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::choose_a_background;

    #[test]
    fn choose_a_background_ability_matches_its_definition() {
        assert_eq!(
            choose_a_background().id,
            terms::KeywordId("702.124/choose-a-background")
        );
        assert_eq!(
            choose_a_background().abilities(),
            Vec::<terms::Modification>::new()
        );
    }
}
