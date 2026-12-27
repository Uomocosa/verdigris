use crate::logic;
use crate::terms;

/// 118.9.
///
/// Some spells have alternative costs. An alternative cost is a cost listed in a spell’s text, or
/// applied to it from another effect, that its controller may pay rather than paying the spell’s
/// mana cost. Alternative costs are usually phrased, “You may [action] rather than pay [this
/// object’s] mana cost,” or “You may cast [this object] without paying its mana cost.” Note that
/// some alternative costs are listed in keywords; see rule 702.
///
/// # Notes
///
/// Carries both halves of paying it: the mana (`mana`, locked in at 601.2f like any mana cost) and
/// the non-mana parts (`parts`, chosen and paid at 601.2h), plus the `condition` that must hold for
/// this cost to be available at all (spectacle and surge, later; `None` is always available).
/// `condition` and the parts' filters are not `Copy`, so neither is this struct: a keyword's
/// parameters are cloned out of the definition instead of copied.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlternativeCost {
    /// The keyword that grants this cost (702.34a flashback, 702.138a escape), read back by
    /// `Condition::PaidAlternativeCost` (702.138b: a spell "escaped" if it was cast with escape).
    pub id: terms::KeywordId,
    /// Which instance of that keyword on the object grants this cost (702.152b: each blitz
    /// instance refers only to its own payments). Numbered like `AdditionalCost::instance`.
    pub instance: u32,
    pub mana: logic::Cost,
    pub parts: Vec<terms::CastCostPart>,
    pub condition: Option<logic::Condition>,
    pub from: terms::ZoneName,
    /// How the granting ability says this spell is cast (transformed, converted or
    /// prototyped): read by `CastForm::for_alternative_cost`, never by comparing
    /// this cost's keyword id.
    pub form: terms::CastFormKind,
    /// 708.2: the characteristics listed for a face-down cast (702.37a morph's 2/2
    /// face-down creature, 702.168a disguise's ward {2} on it), said by
    /// `THIS.may_be_cast_as(..)`. `Some` only on the face-down cast half; the
    /// turn-up half below carries `None` here.
    pub listed: Option<terms::FaceDownCharacteristics>,
    /// 702.37e/702.168d: the cost paid to turn the permanent face up, said by
    /// `THIS.may_be_turned_face_up().by(pay(..))`. `Some` only on the turn-up half
    /// of a face-down ability (from the battlefield, never a cast cost: the cast
    /// readers skip a cost carrying it); the cast half carries `None`.
    pub turn_up_cost: Option<logic::Cost>,
    /// 601.2c: a target the spell requires only because this alternative cost was
    /// chosen (“A spell may require some targets only if an alternative or additional
    /// cost … was chosen for it”); `None` requires none. Mutate writes its target
    /// here (702.140a), and the casting, legality, resolution and copy readers take
    /// it from the cost the spell was cast with, never from a borrowed ability.
    /// Boxed: most alternative costs require no target, and a cost rides inside
    /// `EffectKind` and stack components.
    pub target: Option<Box<logic::Target>>,
    /// 702.35a: when the cast does not happen (declined, or returned before it completes, 732.1),
    /// the card goes to its owner's graveyard instead of staying where it is.
    pub to_graveyard_if_not_cast: bool,
}

impl AlternativeCost {
    /// A mana-only alternative cost: flashback's shape (702.34a), no parts, no condition.
    #[must_use]
    pub fn mana_only(
        id: terms::KeywordId,
        mana: logic::Cost,
        from: impl Into<terms::ZoneName>,
    ) -> Self {
        Self {
            id,
            instance: 0,
            mana,
            parts: Vec::new(),
            condition: None,
            from: from.into(),
            form: terms::CastFormKind::Alternative,
            listed: None,
            turn_up_cost: None,
            target: None,
            to_graveyard_if_not_cast: false,
        }
    }
}

impl AlternativeCost {
    /// 702.35a: “If that player doesn’t, they put this card into their graveyard.”
    #[must_use]
    pub const fn to_graveyard_if_not_cast(mut self) -> Self {
        self.to_graveyard_if_not_cast = true;
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::AlternativeCost;

    #[test]
    fn test_usage() {
        let flashback = AlternativeCost::mana_only(
            terms::KeywordId("702.34a/flashback"),
            logic::Cost::default(),
            terms::ZoneName::Graveyard,
        );
        assert_eq!(flashback.parts, Vec::<terms::CastCostPart>::new());
        assert_eq!(flashback.condition, None);
    }
}
