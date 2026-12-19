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
    /// Tap up to one permanent matching `filter` on the battlefield (702.180a harmonize:
    /// "tapping up to one untapped creature you control"). Optional: choosing none is legal
    /// (`min_count` is 0), so the engine asks once and a decline simply taps nothing.
    TapCreature { filter: logic::Filter },
    /// Sacrifice `count` permanents matching `filter` that the caster controls (701.21a
    /// sacrifice, 702.166a bargain).
    Sacrifice { count: u32, filter: logic::Filter },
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

    /// Harmonize's part (702.180a): tap up to one untapped creature you control (701.26a:
    /// "Only untapped permanents can be tapped"). The filter is the usual permanent-creature
    /// composition plus not tapped; the engine adds the caster's control when it asks.
    #[must_use]
    pub fn tap_creature() -> Self {
        Self::TapCreature {
            filter: logic::Filter::permanent()
                & logic::Filter::card_type(terms::CardType::Creature)
                & !logic::Filter::from_condition(logic::Condition::Has(logic::ComponentRef::of::<
                    terms::Tapped,
                >())),
        }
    }

    #[must_use]
    pub const fn count(&self) -> u32 {
        match self {
            Self::Exile { count, .. }
            | Self::Discard { count, .. }
            | Self::Sacrifice { count, .. } => *count,
            Self::TapCreature { .. } => 1,
        }
    }

    /// The fewest cards this part can be paid with: harmonize's tap is "up to one" (702.180a),
    /// so it can be paid with none; every other part needs exactly `count`.
    #[must_use]
    pub const fn min_count(&self) -> u32 {
        match self {
            Self::TapCreature { .. } => 0,
            Self::Exile { count, .. }
            | Self::Discard { count, .. }
            | Self::Sacrifice { count, .. } => *count,
        }
    }

    #[must_use]
    pub const fn from_zone(&self) -> terms::ZoneName {
        match self {
            Self::Exile { from, .. } => *from,
            Self::Discard { .. } => terms::ZoneName::Hand,
            Self::TapCreature { .. } | Self::Sacrifice { .. } => terms::ZoneName::Battlefield,
        }
    }

    #[must_use]
    pub const fn filter(&self) -> &logic::Filter {
        match self {
            Self::Exile { filter, .. }
            | Self::Discard { filter, .. }
            | Self::Sacrifice { filter, .. }
            | Self::TapCreature { filter } => filter,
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
        let tap_part = CastCostPart::tap_creature();
        assert_eq!(tap_part.count(), 1);
        assert_eq!(tap_part.min_count(), 0);
        assert_eq!(tap_part.from_zone(), terms::ZoneName::Battlefield);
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
    }
}
