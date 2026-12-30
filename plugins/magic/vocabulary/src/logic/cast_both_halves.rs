use crate::logic;
use crate::terms;

/// “Cast both halves” (702.102a), built by
/// `cast_both_halves(THIS).functions_in(HAND)` under `YOU.may(..)`.
///
/// Fuse is not an alternative cost: a fused split spell's total cost includes the
/// mana cost of each half (702.102c), which is the combined definition's mana cost
/// (`terms::CastForm::Fused`'s considered definition), paid like any other mana
/// cost. So this carries no cost at all — only the zone fuse applies in
/// (702.102a: “applies while the card with fuse is in a player's hand”). The
/// engine reads this written carrier (`CardDefinition::has_fuse`), never the
/// keyword's id.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct CastBothHalves {
    pub functions_in: Option<terms::ZoneName>,
}

impl CastBothHalves {
    /// 702.102a: fuse applies while the card is in a player's hand.
    #[must_use]
    pub fn functions_in(mut self, zone: impl Into<terms::ZoneName>) -> Self {
        self.functions_in = Some(zone.into());
        self
    }
}

#[rustfmt::skip]
impl logic::May for CastBothHalves {
    type Output = terms::Modification;

    fn may_by(self, _who: logic::You) -> Self::Output {
        self.into()
    }
}

impl From<CastBothHalves> for terms::Modification {
    fn from(both_halves: CastBothHalves) -> Self {
        Self::CastBothHalves(Box::new(both_halves))
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::THIS;
    use crate::YOU;
    use crate::card_text::cast_both_halves;
    use crate::terms;

    use super::CastBothHalves;

    #[test]
    fn test_usage() {
        let builder = cast_both_halves(THIS);
        assert_eq!(builder.functions_in, None);
        let in_hand = builder.functions_in(HAND);
        assert_eq!(
            in_hand.functions_in,
            Some(terms::ZoneName::Hand),
            "702.102a: fuse applies while the card with fuse is in a player's hand"
        );
        assert_eq!(
            YOU.may(cast_both_halves(THIS).functions_in(HAND)),
            terms::Modification::CastBothHalves(Box::new(CastBothHalves {
                functions_in: Some(terms::ZoneName::Hand),
            })),
            "702.102a: the player may choose to cast both halves rather than choose one half"
        );
        assert_eq!(
            terms::Modification::from(in_hand),
            terms::Modification::CastBothHalves(Box::new(CastBothHalves {
                functions_in: Some(terms::ZoneName::Hand),
            }))
        );
    }
}
