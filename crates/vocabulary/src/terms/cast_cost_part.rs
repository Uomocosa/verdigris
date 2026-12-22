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
/// One non-mana part of the cost of casting a spell (an alternative cost's
/// `terms::AlternativeCost`, or a later additional cost): a number of cards the caster chooses,
/// paid at 601.2h. The mana part stays in `logic::Cost`; this carries only the part that moves or
/// discards other cards, so one shape serves escape's exile (702.138a) and a discard to cast
/// (702.133a jump-start, later).
///
/// # See also
///
/// 701.13a To exile an object, move it to the exile zone from wherever it is. See rule 406,
/// “Exile.”
///
/// 701.9a To discard a card, move it from its owner’s hand to that player’s graveyard.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CastCostPart {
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
}

impl CastCostPart {
    /// Escape's usual part: exile `count` cards from the caster's graveyard (702.138a).
    ///
    /// The filter is `True`: the engine adds the zone restriction (the caster's graveyard) when
    /// it asks for the choice, and zone membership is what makes an entity a card there. A
    /// `Filter::card()` here would not translate into the datalog pick program the choice is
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
    /// is a card-type condition, which the pick program translates; a `Filter::card()` here
    /// would not (`Has(CardDefinition)` is untranslatable, as in `exile_from_graveyard`).
    #[must_use]
    pub const fn discard_land_from_hand(count: u32) -> Self {
        Self::Discard {
            count,
            filter: logic::Filter::card_type(terms::CardType::Land),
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
    /// (web-slinging, 702.188a: the creature returned is tapped, which the engine adds when
    /// it asks for the choice, as it adds "you control" for a tap part).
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
            Self::ChooseOpponent { .. } => 1,
        }
    }

    /// The fewest cards this part can be paid with: harmonize's tap is "up to one" (702.180a),
    /// so it can be paid with none; every other part needs exactly `count`.
    #[must_use]
    pub const fn min_count(&self) -> u32 {
        match self {
            Self::Tap { minimum, .. } => *minimum,
            Self::ChooseOpponent { .. } => 1,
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
            Self::Tap { .. } | Self::Sacrifice { .. } | Self::ReturnToHand { .. } => {
                terms::ZoneName::Battlefield
            }
            Self::ChooseOpponent { .. } => terms::ZoneName::Stack,
        }
    }

    #[must_use]
    pub const fn filter(&self) -> &logic::Filter {
        match self {
            Self::Exile { filter, .. }
            | Self::Discard { filter, .. }
            | Self::Sacrifice { filter, .. }
            | Self::ReturnToHand { filter, .. }
            | Self::Tap { filter, .. }
            | Self::ChooseOpponent { filter } => filter,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::CastCostPart;

    #[test]
    fn test_usage() {
        let escape_part = CastCostPart::exile_from_graveyard(8);
        assert_eq!(escape_part.count(), 8);
        assert_eq!(escape_part.from_zone(), terms::ZoneName::Graveyard);
        let discard = CastCostPart::Discard {
            count: 1,
            filter: escape_part.filter().clone(),
        };
        assert_eq!(discard.count(), 1);
        assert_eq!(discard.from_zone(), terms::ZoneName::Hand);
        let jump_start_part = CastCostPart::discard_from_hand(1);
        assert_eq!(jump_start_part.count(), 1);
        assert_eq!(jump_start_part.from_zone(), terms::ZoneName::Hand);
        assert_eq!(jump_start_part.filter(), discard.filter());
        let tap_part = CastCostPart::tap_up_to(1, escape_part.filter().clone());
        assert_eq!(tap_part.count(), 1);
        assert_eq!(tap_part.min_count(), 0);
        assert_eq!(tap_part.from_zone(), terms::ZoneName::Battlefield);
        let exact_tap_part = CastCostPart::tap_exactly(2, escape_part.filter().clone());
        assert_eq!(exact_tap_part.count(), 2);
        assert_eq!(exact_tap_part.min_count(), 2);
        let retrace_part = CastCostPart::discard_land_from_hand(1);
        assert_eq!(retrace_part.count(), 1);
        assert_eq!(retrace_part.from_zone(), terms::ZoneName::Hand);
        assert_eq!(
            retrace_part.filter(),
            &crate::logic::Filter::card_type(terms::CardType::Land)
        );
        let sacrifice_part = CastCostPart::Sacrifice {
            count: 1,
            filter: escape_part.filter().clone(),
        };
        assert_eq!(sacrifice_part.count(), 1);
        assert_eq!(sacrifice_part.min_count(), 1);
        assert_eq!(sacrifice_part.from_zone(), terms::ZoneName::Battlefield);
        assert_eq!(sacrifice_part.filter(), escape_part.filter());
        let return_part = CastCostPart::return_to_hand(1, escape_part.filter().clone());
        assert_eq!(return_part.count(), 1);
        assert_eq!(return_part.min_count(), 1);
        assert_eq!(return_part.from_zone(), terms::ZoneName::Battlefield);
        assert_eq!(return_part.filter(), escape_part.filter());
        let opponent_part = CastCostPart::ChooseOpponent {
            filter: escape_part.filter().clone(),
        };
        assert_eq!(opponent_part.count(), 1);
        assert_eq!(opponent_part.min_count(), 1);
        assert_eq!(opponent_part.from_zone(), terms::ZoneName::Stack);
        assert_eq!(opponent_part.filter(), escape_part.filter());
    }
}
