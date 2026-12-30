use crate::logic;
use crate::terms;

/// “Splice onto [quality] [cost]” (702.47a), built by
/// `THIS.splice_onto(quality, cost).functions_in(HAND)` under `YOU.may(..)`.
///
/// “You may reveal this card from your hand as you cast a [quality] spell. If you
/// do, that spell gains the text of this card’s rules text and you pay [cost] as
/// an additional cost to cast that spell.” Carried as data, not a rule change or
/// an alternative cost: the casting rules read this carrier to offer the cards
/// that may be spliced onto the spell being cast and to charge the splice cost
/// (601.2b, 601.2f–h), and append the spliced card's own spell effect to the
/// spell's (702.47c/d), never the keyword's id.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Splice {
    /// 702.47a: the quality of spell this card may be spliced onto.
    pub quality: logic::Filter,
    /// 702.47a: the cost paid as an additional cost to cast that spell.
    pub cost: logic::Mana,
    pub functions_in: Option<terms::ZoneName>,
}

impl Splice {
    /// 702.47a: splice is a static ability that functions while a card is in your hand.
    #[must_use]
    pub fn functions_in(mut self, zone: impl Into<terms::ZoneName>) -> Self {
        self.functions_in = Some(zone.into());
        self
    }
}

#[rustfmt::skip]
impl logic::May for Splice {
    type Output = terms::Modification;

    fn may_by(self, _who: logic::You) -> Self::Output {
        self.into()
    }
}

impl From<Splice> for terms::Modification {
    fn from(splice: Splice) -> Self {
        Self::Splice(Box::new(splice))
    }
}

#[cfg(test)]
mod tests {
    use crate::ARCANE;
    use crate::HAND;
    use crate::THIS;
    use crate::YOU;
    use crate::card_text;
    use crate::cost;
    use crate::terms;

    use super::Splice;

    #[test]
    fn test_usage() {
        let builder = THIS.splice_onto(card_text::subtype(ARCANE), cost![1, R]);
        assert_eq!(builder.quality, card_text::subtype(ARCANE));
        assert_eq!(builder.cost, cost![1, R]);
        assert_eq!(builder.functions_in, None);
        let in_hand = builder.functions_in(HAND);
        assert_eq!(
            in_hand.functions_in,
            Some(terms::ZoneName::Hand),
            "702.47a: splice functions while a card is in your hand"
        );
        assert_eq!(
            YOU.may(THIS.splice_onto(card_text::subtype(ARCANE), cost![1, R]).functions_in(HAND)),
            terms::Modification::Splice(Box::new(Splice {
                quality: card_text::subtype(ARCANE),
                cost: cost![1, R],
                functions_in: Some(terms::ZoneName::Hand),
            })),
            "702.47a: you may reveal this card from your hand as you cast an Arcane spell"
        );
        assert_eq!(
            terms::Modification::from(in_hand),
            terms::Modification::Splice(Box::new(Splice {
                quality: card_text::subtype(ARCANE),
                cost: cost![1, R],
                functions_in: Some(terms::ZoneName::Hand),
            }))
        );
    }
}
