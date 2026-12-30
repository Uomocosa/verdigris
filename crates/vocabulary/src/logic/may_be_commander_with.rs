use crate::logic;
use crate::terms;

/// “This may be designated a commander with [quality]” (702.124h–m), written
/// `THIS.may_be_commander_with(quality)` in a partner keyword.
///
/// `quality` is what the other commander must be. Whether the other commander
/// must match back is part of what the ability writes, because the CR asks
/// both shapes: “if each of them has partner” (702.124h), “if each has a
/// ‘partner with [name]’ ability with the other’s name” (702.124i) and “if
/// each of them has friends forever” (702.124j) need a match both ways, while
/// “if one of them is this card and the other is …” (702.124k, 702.124m) asks
/// nothing more of the other card. Carried as data, not a rule change:
/// designation happens before the game begins (702.124a), and the reader
/// (`CardDefinition::may_be_commander_with`) collects what each partner
/// ability wrote so the setup that places two commanders can ask, never a
/// keyword id.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct MayBeCommanderWith {
    /// What the other commander must be.
    pub quality: logic::Filter,
    /// 702.124h/i/j: “each of them …” — the other commander must match this
    /// card’s quality back. False for 702.124k/m: “one of them is this card
    /// and the other is …” — this ability alone allows the pair.
    pub the_other_commander_must_match_too: bool,
}

impl MayBeCommanderWith {
    /// 702.124h/i/j: the other commander must also match this card back, as
    /// this card matches it (“if each of them has …”).
    #[must_use]
    pub const fn the_other_commander_must_match_too(mut self) -> Self {
        self.the_other_commander_must_match_too = true;
        self
    }
}

#[rustfmt::skip]
impl From<logic::MayBeCommanderWith> for terms::Modification {
    fn from(pair: logic::MayBeCommanderWith) -> Self {
        Self::MayBeCommanderWith(Box::new(pair))
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        let one_sided = logic::MayBeCommanderWith {
            quality: card_text::creature(),
            the_other_commander_must_match_too: false,
        };
        assert_eq!(one_sided.quality, card_text::creature());
        assert!(
            !one_sided.the_other_commander_must_match_too,
            "702.124m: one of them is this card and the other answers the quality; \
             nothing more is asked of the other"
        );
        let both_ways = logic::MayBeCommanderWith {
            quality: card_text::creature(),
            the_other_commander_must_match_too: false,
        }
        .the_other_commander_must_match_too();
        assert!(
            both_ways.the_other_commander_must_match_too,
            "702.124h: each of them has partner, so the other must match back"
        );
        assert_eq!(
            terms::Modification::from(one_sided.clone()),
            terms::Modification::MayBeCommanderWith(Box::new(one_sided))
        );
    }
}
