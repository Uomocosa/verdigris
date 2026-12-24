use crate::prelude::*;

/// 702.88a
///
/// Rebound appears on some instants and sorceries. It represents a static ability that functions
/// while the spell is on the stack and may create a delayed triggered ability. “Rebound” means
/// “If this spell was cast from your hand, instead of putting it into your graveyard as it
/// resolves, exile it and, at the beginning of your next upkeep, you may cast this card from exile
/// without paying its mana cost.”
///
/// # Restates
///
/// 702.88b Casting a spell as an effect of its rebound ability follows the rules for paying
/// alternative costs in rules 601.2b and 601.2f–h.
///
/// 702.88c Multiple instances of rebound on the same spell are redundant.
///
/// # Notes
///
/// The exile instead of the graveyard is performed by `r608_2n_graveyard`, the rule that puts a
/// resolving instant or sorcery into its owner's graveyard: when the spell has rebound and was
/// cast from its owner's hand, it exiles the spell instead, with [`rebound_delayed`] as the
/// move's follow-up effect. The follow-up creates the delayed triggered ability on the new
/// object the card became in exile (400.7j); when it fires at the controller's next upkeep
/// (603.7), its object is that exiled card, so `cast_without_paying` names it by
/// `ArgRef::Created` (the delayed trigger's remembered object).
///
/// 702.88a makes rebound a static ability that functions on the stack, not a spell ability, so
/// it stays a keyword with no spell ability; its exile is the 608.2n replacement above.
#[must_use]
pub fn rebound() -> logic::Keyword {
    logic::Keyword::from_plain(ID, Vec::new).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.88a/rebound");

/// The delayed triggered ability rebound creates (702.88a).
///
/// Created when the resolving spell is exiled instead of put into its owner's graveyard: at
/// the beginning of your next upkeep, you may cast this card from exile without paying its
/// mana cost.
#[must_use]
pub fn rebound_delayed() -> logic::Effect {
    delayed(at(the_next(UPKEEP).of(YOU), |_| {
        cast_without_paying(terms::ArgRef::Created)
    }))
}
