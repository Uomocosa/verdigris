use crate::logic;
use crate::terms;

/// 702.47a
///
/// Splice is a static ability that functions while a card is in your hand. “Splice onto
/// [quality] [cost]” means “You may reveal this card from your hand as you cast a [quality]
/// spell. If you do, that spell gains the text of this card’s rules text and you pay [cost]
/// as an additional cost to cast that spell.” Paying a card’s splice cost follows the rules
/// for paying additional costs in rules 601.2b and 601.2f–h.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SpliceAbility {
    /// The keyword granting this splice (702.47a): the id `splice_abilities`
    /// stamps from the keyword that wrote the `Splice` carrier, under which the
    /// splice cost is recorded as paid.
    pub id: terms::KeywordId,
    /// 702.47a: the quality of spell this card may be spliced onto.
    pub quality: logic::Filter,
    /// 702.47a: the cost paid as an additional cost to cast the spell it is spliced onto.
    pub cost: logic::Mana,
}

impl SpliceAbility {
    #[must_use]
    pub const fn new(id: terms::KeywordId, quality: logic::Filter, cost: logic::Mana) -> Self {
        Self { id, quality, cost }
    }
}

#[cfg(test)]
mod tests {
    use crate::ARCANE;
    use crate::card_text;
    use crate::cost;
    use crate::terms;

    use super::SpliceAbility;

    #[test]
    fn test_usage() {
        let ability = SpliceAbility::new(
            terms::KeywordId("702.47a/splice"),
            card_text::subtype(ARCANE),
            cost![1, R],
        );
        assert_eq!(ability.id, terms::KeywordId("702.47a/splice"));
        assert_eq!(ability.quality, card_text::subtype(ARCANE));
        assert_eq!(ability.cost, cost![1, R]);
    }
}
