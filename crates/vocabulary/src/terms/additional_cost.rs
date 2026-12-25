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
/// Carries both halves of paying it: the mana (`mana`, locked in at 601.2f like any mana cost)
/// and the non-mana parts (`parts`, chosen and paid at 601.2h), plus `repeatable` for a cost
/// that may be paid any number of times (multikicker, 702.33c; squad, 702.157a) and `when`
/// for when the cost is announced: an announced cost (601.2b) is put to the caster as a `MAY`,
/// entwine's cost (702.42a) is paid when all modes are chosen instead, escalate's
/// (702.120a) once for each mode beyond the first, and a spree mode's own cost (700.2h,
/// 702.172a) when that mode is chosen. Whether it was paid is read back from the
/// spell's paid marker by `Condition::PaidAdditionalCost` (702.33d: “If a spell’s controller
/// declares the intention to pay any of that spell’s kicker costs, that spell has been
/// “kicked.””).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AdditionalCost {
    /// The keyword that grants this cost (702.33a kicker, 702.27a buyback), read back by
    /// `Condition::PaidAdditionalCost`.
    pub id: terms::KeywordId,
    /// Which instance of that keyword on the object grants this cost (702.157b: each squad
    /// instance is paid separately). Numbered per keyword id on the object when the keyword's
    /// abilities are stamped (`Keyword::abilities_with_instance`); a repeatable cost is one
    /// instance paid any number of times.
    pub instance: u32,
    pub mana: logic::Cost,
    pub parts: Vec<terms::CastCostPart>,
    /// The zone the spell must be cast from for this cost to apply (702.81a retrace:
    /// cast from the graveyard; 702.133a jump-start alike). `None` applies to a cast
    /// from any zone. A cast from a zone this names needs this cost paid when no
    /// alternative cost was paid: the permission to cast from there is this ability's
    /// (601.3), so declining it leaves no permission.
    pub from: Option<terms::ZoneName>,
    /// When the cost is announced as the spell is cast (601.2b, 702.42a, 702.120a).
    pub when: terms::AdditionalCostWhen,
    /// “Any number of times” (702.33c multikicker, 702.157a squad): the caster is asked again
    /// after each payment until they decline.
    pub repeatable: bool,
}

impl AdditionalCost {
    /// An optional mana-only additional cost: kicker's shape (702.33a). Add
    /// `.any_number_of_times()` for multikicker (702.33c).
    #[must_use]
    pub const fn optional(id: terms::KeywordId, mana: logic::Cost) -> Self {
        Self {
            id,
            instance: 0,
            mana,
            parts: Vec::new(),
            from: None,
            when: terms::AdditionalCostWhen::Announced,
            repeatable: false,
        }
    }

    /// “Any number of times” (702.33c multikicker, 702.157a squad, 702.56a replicate): the
    /// caster is asked again after each payment until they decline.
    #[must_use]
    pub const fn any_number_of_times(mut self) -> Self {
        self.repeatable = true;
        self
    }

    /// Entwine's cost (702.42a): paid when the player chooses all modes instead of just the
    /// number specified, never put to the caster as a separate `MAY`.
    #[must_use]
    pub const fn to_choose_all_modes(
        id: terms::KeywordId,
        mana: logic::Cost,
        parts: Vec<terms::CastCostPart>,
    ) -> Self {
        Self {
            id,
            instance: 0,
            mana,
            parts,
            from: None,
            when: terms::AdditionalCostWhen::ToChooseAllModes,
            repeatable: false,
        }
    }

    /// Escalate's cost (702.120a): paid once for each mode chosen beyond the first, so
    /// `mana` and `parts` are charged that many times.
    #[must_use]
    pub const fn for_each_mode_beyond_first(
        id: terms::KeywordId,
        mana: logic::Cost,
        parts: Vec<terms::CastCostPart>,
    ) -> Self {
        Self {
            id,
            instance: 0,
            mana,
            parts,
            from: None,
            when: terms::AdditionalCostWhen::ForEachModeBeyondFirst,
            repeatable: false,
        }
    }

    /// One spree mode's own cost (700.2h, 702.172a): paid when that mode is chosen, never put to
    /// the caster as a separate `MAY`; `terms::Modes::mode_costs` holds one at the mode's index.
    #[must_use]
    pub const fn for_chosen_mode(
        id: terms::KeywordId,
        mana: logic::Cost,
        parts: Vec<terms::CastCostPart>,
    ) -> Self {
        Self {
            id,
            instance: 0,
            mana,
            parts,
            from: None,
            when: terms::AdditionalCostWhen::ForChosenMode,
            repeatable: false,
        }
    }

    /// An optional “you may sacrifice a [filter]” with no mana part (702.166a bargain:
    /// “As an additional cost to cast this spell, you may sacrifice an artifact,
    /// enchantment, or token”).
    /// An optional “you may choose an opponent” with no mana part (702.174a gift:
    /// “As an additional cost to cast this spell, you may choose an opponent”). The choice
    /// itself is one `CastCostPart::ChooseOpponent` part, paid by recording the chosen
    /// player on the spell.
    #[must_use]
    pub fn choose_opponent(id: terms::KeywordId, filter: logic::Filter) -> Self {
        Self {
            id,
            instance: 0,
            mana: logic::Cost::default(),
            parts: vec![terms::CastCostPart::ChooseOpponent { filter }],
            from: None,
            when: terms::AdditionalCostWhen::Announced,
            repeatable: false,
        }
    }

    #[must_use]
    pub fn sacrifice(id: terms::KeywordId, filter: logic::Filter) -> Self {
        Self {
            id,
            instance: 0,
            mana: logic::Cost::default(),
            parts: vec![terms::CastCostPart::Sacrifice { count: 1, filter }],
            from: None,
            when: terms::AdditionalCostWhen::Announced,
            repeatable: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::AdditionalCost;

    #[test]
    fn test_usage() {
        let kicker =
            AdditionalCost::optional(terms::KeywordId("702.33a/kicker"), logic::Cost::default());
        assert_eq!(kicker.parts, Vec::<terms::CastCostPart>::new());
        assert_eq!(kicker.when, terms::AdditionalCostWhen::Announced);
        assert!(!kicker.repeatable);
        let entwine = AdditionalCost::to_choose_all_modes(
            terms::KeywordId("702.42a/entwine"),
            logic::Cost::default(),
            Vec::new(),
        );
        assert_eq!(entwine.when, terms::AdditionalCostWhen::ToChooseAllModes);
        assert!(!entwine.repeatable);
        let escalate = AdditionalCost::for_each_mode_beyond_first(
            terms::KeywordId("702.120a/escalate"),
            logic::Cost::default(),
            Vec::new(),
        );
        assert_eq!(
            escalate.when,
            terms::AdditionalCostWhen::ForEachModeBeyondFirst
        );
        let spree_mode = AdditionalCost::for_chosen_mode(
            terms::KeywordId("702.172a/spree"),
            logic::Cost::default(),
            Vec::new(),
        );
        assert_eq!(spree_mode.when, terms::AdditionalCostWhen::ForChosenMode);
        assert!(!spree_mode.repeatable);
        let bargain_cost = AdditionalCost::sacrifice(
            terms::KeywordId("702.166a/bargain"),
            logic::Filter::from_condition(logic::Condition::True),
        );
        assert_eq!(bargain_cost.mana, logic::Cost::default());
        assert_eq!(
            bargain_cost.parts,
            vec![terms::CastCostPart::Sacrifice {
                count: 1,
                filter: logic::Filter::from_condition(logic::Condition::True),
            }]
        );
        assert_eq!(bargain_cost.when, terms::AdditionalCostWhen::Announced);
        assert!(!bargain_cost.repeatable);
        let gift_cost = AdditionalCost::choose_opponent(
            terms::KeywordId("702.174a/gift"),
            logic::Filter::from_condition(logic::Condition::True),
        );
        assert_eq!(gift_cost.mana, logic::Cost::default());
        assert_eq!(
            gift_cost.parts,
            vec![terms::CastCostPart::ChooseOpponent {
                filter: logic::Filter::from_condition(logic::Condition::True),
            }]
        );
        assert_eq!(gift_cost.when, terms::AdditionalCostWhen::Announced);
        assert!(!gift_cost.repeatable);
    }
}
