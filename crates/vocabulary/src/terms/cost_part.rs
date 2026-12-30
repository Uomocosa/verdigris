use crate::card_text;
use crate::logic;
use crate::terms;

/// 601.2f
///
/// The player determines the total cost of the spell. Usually this is just the mana cost. Some
/// spells have additional or alternative costs. Some effects may increase or reduce the cost to
/// pay, or may provide other alternative costs. Costs may include paying mana, tapping
/// permanents, sacrificing permanents, discarding cards, and so on. The total cost is the mana
/// cost or alternative cost (as determined in rule 601.2b), plus all additional costs and cost
/// increases, and minus all cost reductions. If multiple cost reductions apply, the player may
/// apply them in any order. If the mana component of the total cost is reduced to nothing by cost
/// reduction effects, it is considered to be {0}. It can’t be reduced to less than {0}. Once the
/// total cost is determined, any effects that directly affect the total cost are applied. Then the
/// resulting total cost becomes “locked in.” If effects would change the total cost after this
/// time, they have no effect.
///
/// # Notes
///
/// One non-mana part of a cost (118.1: "A cost is an action or payment necessary to take
/// another action"): a number of cards or permanents the payer chooses, paid at 601.2h
/// (for activations, by 602.2b). The mana part stays in `logic::Mana`; this carries the rest,
/// so one shape serves escape's exile (702.138a), a discard to cast (702.133a jump-start) and
/// an activation's `{T}` on its source (702.122a crew's tap of other creatures is `TapOthers`).
/// Casting a spell pays the parts that move or discard cards; activating an ability pays
/// `Permanent`, `SelfCost`, `TapOthers`, `ReturnToHand` (one) and `ExileMaterials`. A part in
/// the wrong place is refused at payment (601.2h, 732), never silently skipped.
///
/// # See also
///
/// 701.13a To exile an object, move it to the exile zone from wherever it is. See rule 406,
/// “Exile.”
///
/// 701.9a To discard a card, move it from its owner’s hand to that player’s graveyard.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum CostPart {
    /// Exile `count` cards matching `filter` from `from`, the caster's choice (702.138a escape:
    /// "Exile eight other cards from your graveyard"). The spell itself is on the stack when the
    /// choice is made, so a graveyard part cannot choose it; the engine also excludes the source.
    Exile {
        count: u32,
        from: terms::ZoneName,
        filter: logic::Filter,
    },
    /// Discard `count` cards matching `filter` from the caster's hand (701.9a names the hand, so no
    /// zone is carried). Jump-start and retrace will pay this as an additional cost (702.133a).
    Discard { count: u32, filter: logic::Filter },
    /// Tap `count` permanents matching `filter` on the battlefield (701.26a: only untapped
    /// permanents can be tapped). `minimum` is how many must be tapped: harmonize taps up to
    /// one (702.180a), conspire taps exactly two (702.78a).
    Tap {
        count: u32,
        minimum: u32,
        filter: logic::Filter,
    },
    /// Sacrifice `count` permanents matching `filter` that the caster controls (701.21a
    /// sacrifice, 702.166a bargain).
    Sacrifice { count: u32, filter: logic::Filter },
    /// Return `count` permanents matching `filter` that the caster controls to their owner's
    /// hand (702.188a web-slinging: "returning a tapped creature you control to its owner's
    /// hand"). Paid at 601.2h as a zone change to the owner's hand.
    ReturnToHand { count: u32, filter: logic::Filter },
    /// Choose one opponent matching `filter` (702.174a gift: “As an additional cost to cast
    /// this spell, you may choose an opponent”). The choice names no permanent and moves no
    /// card: paying it records the chosen player on the spell (`GiftPromisedTo`).
    ChooseOpponent { filter: logic::Filter },
    /// `{T}` or `{Q}` on the source, as an activation cost part (see `PermanentActivation`).
    Permanent(terms::PermanentActivation),
    /// Discard, exile, reveal or sacrifice this card or permanent as part of the cost.
    SelfCost(terms::SelfCost),
    /// Tap other untapped creatures you control (702.122a crew and 702.171a saddle tap any
    /// number with a total power; 702.184a station taps exactly one). Not a {T}/{Q} symbol on
    /// the source, so it is not a `Permanent` part.
    TapOthers(terms::TapOthers),
    /// Exile the materials from among permanents the activator controls and/or cards in the
    /// activator's graveyard (702.167a craft). The activator chooses the materials while
    /// activating (602.2); they are exiled when the cost is paid (601.2h, applied to
    /// activations by 602.2b).
    ExileMaterials(terms::ExileMaterials),
}

impl From<terms::PermanentActivation> for CostPart {
    fn from(permanent: terms::PermanentActivation) -> Self {
        Self::Permanent(permanent)
    }
}

impl From<terms::SelfCost> for CostPart {
    fn from(self_cost: terms::SelfCost) -> Self {
        Self::SelfCost(self_cost)
    }
}

impl From<terms::TapOthers> for CostPart {
    fn from(tap_others: terms::TapOthers) -> Self {
        Self::TapOthers(tap_others)
    }
}

impl From<terms::ExileMaterials> for CostPart {
    fn from(materials: terms::ExileMaterials) -> Self {
        Self::ExileMaterials(materials)
    }
}

impl CostPart {
    /// Escape's usual part: exile `count` cards from the caster's graveyard (702.138a).
    ///
    /// The filter is `True`: the engine adds the zone restriction (the caster's graveyard) when
    /// it asks for the choice, and zone membership is what makes an entity a card there. A
    /// `card()` here would not translate into the datalog pick program the choice is
    /// legality-checked with (`Has(CardDefinition)` is untranslatable).
    #[must_use]
    pub const fn exile_from_graveyard(count: u32) -> Self {
        Self::Exile {
            count,
            from: terms::ZoneName::Graveyard,
            filter: logic::Filter::from_condition(logic::Condition::True),
        }
    }

    /// Jump-start's part: discard `count` cards from the caster's hand (702.133a). The filter
    /// is `True` for the same reason as `exile_from_graveyard`: the engine adds the hand
    /// restriction when it asks for the choice.
    #[must_use]
    pub const fn discard_from_hand(count: u32) -> Self {
        Self::Discard {
            count,
            filter: logic::Filter::from_condition(logic::Condition::True),
        }
    }

    /// Retrace's part: discard `count` land cards from the caster's hand (702.81a). The filter
    /// is a card-type condition, which the pick program translates; a `card()` here
    /// would not (`Has(CardDefinition)` is untranslatable, as in `exile_from_graveyard`).
    #[must_use]
    pub const fn discard_land_from_hand(count: u32) -> Self {
        Self::Discard {
            count,
            filter: card_text::card_type(terms::CardType::Land),
        }
    }

    /// Tap up to `count` permanents matching `filter` (harmonize, 702.180a). Choosing none
    /// is legal (`minimum` is 0).
    #[must_use]
    pub const fn tap_up_to(count: u32, filter: logic::Filter) -> Self {
        Self::Tap {
            count,
            minimum: 0,
            filter,
        }
    }

    /// Return exactly `count` permanents matching `filter` to their owner's hand
    /// (web-slinging, 702.188a: the creature returned is tapped — the filter the card writes
    /// says so, `tapped()`; the engine adds nothing).
    #[must_use]
    pub const fn return_to_hand(count: u32, filter: logic::Filter) -> Self {
        Self::ReturnToHand { count, filter }
    }

    /// Tap exactly `count` permanents matching `filter` (conspire, 702.78a).
    #[must_use]
    pub const fn tap_exactly(count: u32, filter: logic::Filter) -> Self {
        Self::Tap {
            count,
            minimum: count,
            filter,
        }
    }

    #[must_use]
    pub const fn count(&self) -> u32 {
        match self {
            Self::Exile { count, .. }
            | Self::Discard { count, .. }
            | Self::Sacrifice { count, .. }
            | Self::ReturnToHand { count, .. }
            | Self::Tap { count, .. } => *count,
            Self::ChooseOpponent { .. }
            | Self::Permanent(_)
            | Self::SelfCost(_)
            | Self::TapOthers(terms::TapOthers::OneOther) => 1,
            Self::TapOthers(terms::TapOthers::TotalPower(_)) => 0,
            Self::ExileMaterials(materials) => materials.count(),
        }
    }

    /// The fewest cards this part can be paid with: harmonize's tap is "up to one" (702.180a),
    /// so it can be paid with none; every other part needs exactly `count`.
    #[must_use]
    pub const fn min_count(&self) -> u32 {
        match self {
            Self::Tap { minimum, .. } => *minimum,
            Self::ChooseOpponent { .. }
            | Self::Permanent(_)
            | Self::SelfCost(_)
            | Self::TapOthers(terms::TapOthers::OneOther) => 1,
            Self::TapOthers(terms::TapOthers::TotalPower(_)) => 0,
            Self::ExileMaterials(materials) => materials.minimum,
            Self::Exile { count, .. }
            | Self::Discard { count, .. }
            | Self::ReturnToHand { count, .. }
            | Self::Sacrifice { count, .. } => *count,
        }
    }

    #[must_use]
    pub const fn from_zone(&self) -> terms::ZoneName {
        match self {
            Self::Exile { from, .. } => *from,
            Self::Discard { .. } => terms::ZoneName::Hand,
            Self::Tap { .. }
            | Self::Sacrifice { .. }
            | Self::ReturnToHand { .. }
            | Self::Permanent(_)
            | Self::SelfCost(_)
            | Self::TapOthers(_)
            | Self::ExileMaterials(_) => terms::ZoneName::Battlefield,
            Self::ChooseOpponent { .. } => terms::ZoneName::Stack,
        }
    }

    /// The filter a part chooses by, or `None` for a part that names its object itself
    /// (`{T}`/`{Q}` on the source, this card, a tap-others bound).
    #[must_use]
    pub const fn filter(&self) -> Option<&logic::Filter> {
        match self {
            Self::Exile { filter, .. }
            | Self::Discard { filter, .. }
            | Self::Sacrifice { filter, .. }
            | Self::ReturnToHand { filter, .. }
            | Self::Tap { filter, .. }
            | Self::ChooseOpponent { filter } => Some(filter),
            Self::ExileMaterials(materials) => Some(&*materials.filter),
            Self::Permanent(_) | Self::SelfCost(_) | Self::TapOthers(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::CostPart;

    #[test]
    fn test_usage() {
        let escape_part = CostPart::exile_from_graveyard(8);
        assert_eq!(escape_part.count(), 8);
        assert_eq!(escape_part.from_zone(), terms::ZoneName::Graveyard);
        let discard = CostPart::Discard {
            count: 1,
            filter: escape_part.filter().cloned().expect("the escape part filters by True"),
        };
        assert_eq!(discard.count(), 1);
        assert_eq!(discard.from_zone(), terms::ZoneName::Hand);
        let jump_start_part = CostPart::discard_from_hand(1);
        assert_eq!(jump_start_part.count(), 1);
        assert_eq!(jump_start_part.from_zone(), terms::ZoneName::Hand);
        assert_eq!(jump_start_part.filter(), discard.filter());
        let tap_part = CostPart::tap_up_to(
            1,
            escape_part.filter().cloned().expect("the escape part filters by True"),
        );
        assert_eq!(tap_part.count(), 1);
        assert_eq!(tap_part.min_count(), 0);
        assert_eq!(tap_part.from_zone(), terms::ZoneName::Battlefield);
        let exact_tap_part = CostPart::tap_exactly(
            2,
            escape_part.filter().cloned().expect("the escape part filters by True"),
        );
        assert_eq!(exact_tap_part.count(), 2);
        assert_eq!(exact_tap_part.min_count(), 2);
        let retrace_part = CostPart::discard_land_from_hand(1);
        assert_eq!(retrace_part.count(), 1);
        assert_eq!(retrace_part.from_zone(), terms::ZoneName::Hand);
        assert_eq!(
            retrace_part.filter(),
            Some(&crate::card_text::card_type(terms::CardType::Land))
        );
        let sacrifice_part = CostPart::Sacrifice {
            count: 1,
            filter: escape_part.filter().cloned().expect("the escape part filters by True"),
        };
        assert_eq!(sacrifice_part.count(), 1);
        assert_eq!(sacrifice_part.min_count(), 1);
        assert_eq!(sacrifice_part.from_zone(), terms::ZoneName::Battlefield);
        assert_eq!(sacrifice_part.filter(), escape_part.filter());
        let return_part = CostPart::return_to_hand(
            1,
            escape_part.filter().cloned().expect("the escape part filters by True"),
        );
        assert_eq!(return_part.count(), 1);
        assert_eq!(return_part.min_count(), 1);
        assert_eq!(return_part.from_zone(), terms::ZoneName::Battlefield);
        assert_eq!(return_part.filter(), escape_part.filter());
        let opponent_part = CostPart::ChooseOpponent {
            filter: escape_part.filter().cloned().expect("the escape part filters by True"),
        };
        assert_eq!(opponent_part.count(), 1);
        assert_eq!(opponent_part.min_count(), 1);
        assert_eq!(opponent_part.from_zone(), terms::ZoneName::Stack);
        assert_eq!(opponent_part.filter(), escape_part.filter());
        let permanent_part = CostPart::Permanent(terms::PermanentActivation::Tap);
        assert_eq!(permanent_part.count(), 1);
        assert_eq!(permanent_part.filter(), None);
        let self_part = CostPart::SelfCost(terms::SelfCost::Discard);
        assert_eq!(self_part.count(), 1);
        assert_eq!(self_part.from_zone(), terms::ZoneName::Battlefield);
        let tap_others_part = CostPart::TapOthers(terms::TapOthers::OneOther);
        assert_eq!(tap_others_part.count(), 1);
        assert_eq!(tap_others_part.filter(), None);
    }
}
