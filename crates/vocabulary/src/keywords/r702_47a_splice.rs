use crate::prelude::*;

/// 702.47a
///
/// Splice is a static ability that functions while a card is in your hand. “Splice onto
/// [quality] [cost]” means “You may reveal this card from your hand as you cast a [quality]
/// spell. If you do, that spell gains the text of this card’s rules text and you pay [cost]
/// as an additional cost to cast that spell.” Paying a card’s splice cost follows the rules
/// for paying additional costs in rules 601.2b and 601.2f–h.
///
/// # See also
///
/// 702.47b You can’t choose to use a splice ability if you can’t make the required choices
/// (targets, etc.) for that card’s rules text. You can’t splice any one card onto the same
/// spell more than once. If you’re splicing more than one card onto a spell, reveal them
/// all at once and choose the order in which their effects will happen. The effects of the
/// main spell must happen first.
///
/// 702.47c The spell has the characteristics of the main spell, plus the rules text of each
/// of the spliced cards. This is a text-changing effect (see rule 612, “Text-Changing
/// Effects”). The spell doesn’t gain any other characteristics (name, mana cost, color,
/// supertypes, card types, subtypes, etc.) of the spliced cards. Text gained by the spell
/// that refers to a card by name refers to the spell on the stack, not the card from which
/// the text was copied.
///
/// 702.47d Choose targets for the added text normally (see rule 601.2c). Note that a spell
/// with one or more targets won’t resolve if all of its targets are illegal on resolution.
///
/// 702.47e The spell loses any splice changes once it leaves the stack for any reason.
///
/// # Notes
///
/// The splice is carried as keyword data (`terms::SpliceAbility`): the quality of spell it
/// may be spliced onto and its splice cost (702.47a). At 601.2b the caster is offered the
/// cards in their hand with splice onto that spell (`r601_2c`); choosing one reveals it
/// (it stays in hand), pays its cost as an additional cost (601.2f–h), and appends its
/// spell effect after the main spell’s own effect, in the chosen order when several are
/// spliced (702.47b), so targets for the added text are chosen normally at 601.2c
/// (702.47d) and the spell keeps the main spell’s characteristics (702.47c). A card that
/// cannot make the required choices for its text is not offered (702.47b). Text gained by
/// the spell that refers to a card by name refers to the spell on the stack (702.47c):
/// the appended effect is read as the spell’s own, so a self-reference in it resolves to
/// the spell, not to the card in hand.
#[must_use]
pub fn splice_onto(quality: logic::Filter, cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::SpliceAbility::new(ID, quality, cost),
        |_splice| Vec::new(),
    )
}

pub const ID: terms::KeywordId = terms::KeywordId("702.47a/splice");

#[cfg(test)]
mod tests {
    use crate::ARCANE;
    use crate::card_text;
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::splice_onto;

    #[test]
    fn test_usage() {
        let keyword = splice_onto(card_text::subtype(ARCANE), cost![1, R]);
        assert_eq!(keyword.id, terms::KeywordId("702.47a/splice"));
        assert_eq!(keyword.abilities(), Vec::new());
        let card = cards::instant("Glacial Ray", cost![R]).keyword(keyword);
        assert_eq!(
            card.splice_abilities(),
            vec![terms::SpliceAbility::new(
                terms::KeywordId("702.47a/splice"),
                card_text::subtype(ARCANE),
                cost![1, R]
            )]
        );
        assert_eq!(
            cards::instant("Reach Through Mists", cost![U]).splice_abilities(),
            Vec::new()
        );
        let _ = logic::Cost::default();
        let _ = keywords::splice_onto;
    }
}
