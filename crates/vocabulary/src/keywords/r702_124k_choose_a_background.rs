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
/// The line below writes the other commander’s quality: a legendary Background
/// enchantment card (205.3h). It asks for no match back — 702.124k says “if one
/// of them is this card and the other is a legendary Background enchantment
/// card” — so a Background with a partner ability of its own still pairs with
/// this card, that other ability simply unused. The Background card itself
/// writes no partner quality, which is how the pair check knows the designation needs this card:
/// a legendary Background may be one of two commanders only with a card whose
/// written quality it matches. Deck construction only: this engine has no
/// deck-construction phase — a `MockGame` setup placing two cards in the command
/// zone (`commanders`) is the designation, and it is checked there against what
/// each card wrote (`CardDefinition::may_be_commander_with`), never against this
/// keyword’s id.
#[keyword("702.124/choose-a-background")]
pub fn choose_a_background() -> logic::Keyword {
    THIS.may_be_commander_with(
        logic::Filter::card_type(terms::CardType::Enchantment)
            & supertype(LEGENDARY)
            & subtype(BACKGROUND),
    )
}
