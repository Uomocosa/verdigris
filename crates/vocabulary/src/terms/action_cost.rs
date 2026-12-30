use crate::logic;
use crate::terms;

/// 118.8, 118.9, 601.2f.
///
/// Some spells and abilities have additional costs. An additional cost is a cost listed in a
/// spell’s rules text, or applied to a spell or ability from another effect, that its controller
/// must pay at the same time they pay the spell’s mana cost or the ability’s activation cost.
/// Some spells have alternative costs. An alternative cost is a cost listed in a spell’s text, or
/// applied to it from another effect, that its controller may pay rather than paying the spell’s
/// mana cost. The player determines the total cost of the spell. Usually this is just the mana
/// cost. Some spells have additional or alternative costs. Some effects may increase or reduce
/// the cost to pay, or may provide other alternative costs. Costs may include paying mana,
/// tapping permanents, sacrificing permanents, discarding cards, and so on. The total cost is
/// the mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs
/// and cost increases, and minus all cost reductions.
///
/// # Notes
///
/// One cost an ability grants: `rather_than` is `Some(MANA_COST)` when the cost is paid rather
/// than the spell’s mana cost (118.9) and `None` when it is paid on top of the mana cost
/// (118.8). What is paid is `pay`, one `logic::Cost`; the keyword that grants it stamps its own id
/// and instance onto the cost in `Keyword::abilities`. The fields only the rather-than case
/// uses (`condition`, `form`, `listed`, `turn_up_cost`, `target`,
/// `otherwise`) default to none on a paid-on-top cost, and `when` /
/// `repeatable` default to announced / false on a rather-than cost. The turn-up half of a
/// face-down ability (702.37e) carries `turn_up_cost` and rides this carrier from the
/// battlefield; the cast readers skip a cost carrying it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ActionCost {
    /// The keyword that grants this cost (702.34a flashback, 702.33a kicker), read back by
    /// `Condition::PaidAlternativeCost` / `Condition::PaidAdditionalCost`.
    pub id: terms::KeywordId,
    /// Which instance of that keyword on the object grants this cost (blitz, 702.152b;
    /// squad, 702.157b). Numbered per keyword id on the object when the keyword's abilities
    /// are stamped (`Keyword::abilities_with_instance`).
    pub instance: u32,
    /// What is paid (118.1): one cost, its mana part and its other parts.
    pub pay: logic::Cost,
    /// `Some(MANA_COST)`: paid rather than the spell’s mana cost (118.9). `None`: paid on top
    /// of the mana cost (118.8).
    pub rather_than: Option<terms::ManaCost>,
    /// The zone the spell must be cast from for this cost to apply. For a rather-than cost
    /// this is always `Some` (the caster’s hand unless stated, e.g. 702.34a flashback from
    /// the graveyard); for a paid-on-top cost `None` applies to a cast from any zone, and
    /// `Some(zone)` ties the cost to that zone (702.81a retrace), where declining it leaves
    /// no permission to cast from there (601.3).
    pub from: Option<terms::ZoneName>,
    /// The condition that must hold for this cost to be available at all (spectacle and
    /// surge, later; `None` is always available).
    pub condition: Option<logic::Condition>,
    /// How the granting ability says this spell is cast (transformed, converted or
    /// prototyped): read by `CastForm::for_alternative_cost`, never by comparing this
    /// cost's keyword id. `Alternative` on a paid-on-top cost.
    pub form: terms::CastFormKind,
    /// 708.2: the characteristics listed for a face-down cast (702.37a morph's 2/2
    /// face-down creature, 702.168a disguise's ward {2} on it), said by
    /// `THIS.may_be_cast_as(..)`. `Some` only on the face-down cast half; the turn-up half
    /// below carries `None` here.
    pub listed: Option<terms::FaceDownCharacteristics>,
    /// 702.37e/702.168d: the cost paid to turn the permanent face up, said by
    /// `THIS.may_be_turned_face_up().by(pay(..))`. `Some` only on the turn-up half of a
    /// face-down ability (from the battlefield, never a cast cost: the cast readers skip a
    /// cost carrying it); the cast half carries `None`.
    pub turn_up_cost: Option<logic::Mana>,
    /// 702.160a: the alternative power and toughness said by
    /// `cast_prototyped(THIS).using(cost, power_toughness)`. `Some` only on a
    /// prototyped cost; `CardDefinition::prototype_abilities` reads it back
    /// from the keyword's abilities.
    pub prototype_power_toughness: Option<terms::PowerToughness>,
    /// 601.2c: a target the spell requires only because this cost was chosen (“A spell may
    /// require some targets only if an alternative or additional cost … was chosen for it”);
    /// `None` requires none. Mutate writes its target here (702.140a), and the casting,
    /// legality, resolution and copy readers take it from the cost the spell was cast with,
    /// never from a borrowed ability. Boxed: most costs require no target, and a cost rides
    /// inside `EffectKind` and stack components.
    pub target: Option<Box<logic::Target>>,
    /// When the cost is announced as the spell is cast (601.2b, 702.42a, 702.120a): an
    /// announced cost is put to the caster as a `MAY`, entwine's cost (702.42a) is paid when
    /// all modes are chosen instead, escalate's (702.120a) once for each mode beyond the
    /// first, and a spree mode's own cost (700.2h, 702.172a) when that mode is chosen.
    pub when: terms::AdditionalCostWhen,
    /// “Any number of times” (702.33c multikicker, 702.157a squad): the caster is asked again
    /// after each payment until they decline.
    pub repeatable: bool,
    /// The `.otherwise` effect of an enclosing “may cast it … If that player doesn't”
    /// (702.35a): performed when the cast is declined, and again when a cast that
    /// started is returned before it completes (732.1), so the card does not stay
    /// where the cost takes it from. `None` on every other cost. Boxed: most costs
    /// carry none, and a cost rides inside `EffectKind` and stack components.
    pub otherwise: Option<Box<logic::Effect>>,
}

impl ActionCost {
    /// A mana-only cost paid rather than the mana cost: flashback's shape (702.34a), no
    /// parts, no condition.
    #[must_use]
    pub fn mana_only(
        id: terms::KeywordId,
        mana: logic::Mana,
        from: impl Into<terms::ZoneName>,
    ) -> Self {
        Self {
            id,
            instance: 0,
            pay: logic::Cost {
                mana,
                parts: Vec::new(),
            },
            rather_than: Some(terms::MANA_COST),
            condition: None,
            from: Some(from.into()),
            form: terms::CastFormKind::Alternative,
            listed: None,
            turn_up_cost: None,
            prototype_power_toughness: None,
            target: None,
            when: terms::AdditionalCostWhen::Announced,
            repeatable: false,
            otherwise: None,
        }
    }

    /// An optional mana-only cost paid on top of the mana cost: kicker's shape (702.33a). Add
    /// `.any_number_of_times()` for multikicker (702.33c).
    #[must_use]
    pub const fn optional(id: terms::KeywordId, mana: logic::Mana) -> Self {
        Self {
            id,
            instance: 0,
            pay: logic::Cost {
                mana,
                parts: Vec::new(),
            },
            rather_than: None,
            condition: None,
            from: None,
            form: terms::CastFormKind::Alternative,
            listed: None,
            turn_up_cost: None,
            prototype_power_toughness: None,
            target: None,
            when: terms::AdditionalCostWhen::Announced,
            repeatable: false,
            otherwise: None,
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
    pub fn to_choose_all_modes(
        id: terms::KeywordId,
        mana: logic::Mana,
        parts: Vec<terms::CostPart>,
    ) -> Self {
        Self {
            when: terms::AdditionalCostWhen::ToChooseAllModes,
            pay: logic::Cost { mana, parts },
            ..Self::optional(id, logic::Mana::default())
        }
    }

    /// Escalate's cost (702.120a): paid once for each mode chosen beyond the first, so
    /// `mana` and `parts` are charged that many times.
    #[must_use]
    pub fn for_each_mode_beyond_first(
        id: terms::KeywordId,
        mana: logic::Mana,
        parts: Vec<terms::CostPart>,
    ) -> Self {
        Self {
            when: terms::AdditionalCostWhen::ForEachModeBeyondFirst,
            pay: logic::Cost { mana, parts },
            ..Self::optional(id, logic::Mana::default())
        }
    }

    /// One spree mode's own cost (700.2h, 702.172a): paid when that mode is chosen, never put
    /// to the caster as a separate `MAY`; `terms::Modes::mode_costs` holds one at the mode's
    /// index.
    #[must_use]
    pub fn for_chosen_mode(
        id: terms::KeywordId,
        mana: logic::Mana,
        parts: Vec<terms::CostPart>,
    ) -> Self {
        Self {
            when: terms::AdditionalCostWhen::ForChosenMode,
            pay: logic::Cost { mana, parts },
            ..Self::optional(id, logic::Mana::default())
        }
    }

    /// An optional “you may sacrifice a [filter]” with no mana part, paid on top (702.166a
    /// bargain: “As an additional cost to cast this spell, you may sacrifice an artifact,
    /// enchantment, or token”).
    #[must_use]
    pub fn sacrifice(id: terms::KeywordId, filter: logic::Filter) -> Self {
        Self {
            pay: logic::Cost {
                mana: logic::Mana::default(),
                parts: vec![terms::CostPart::Sacrifice { count: 1, filter }],
            },
            ..Self::optional(id, logic::Mana::default())
        }
    }

    /// An optional “you may choose an opponent” with no mana part, paid on top (702.174a
    /// gift: “As an additional cost to cast this spell, you may choose an opponent”). The
    /// choice itself is one `CostPart::ChooseOpponent` part, paid by recording the chosen
    /// player on the spell.
    #[must_use]
    pub fn choose_opponent(id: terms::KeywordId, filter: logic::Filter) -> Self {
        Self {
            pay: logic::Cost {
                mana: logic::Mana::default(),
                parts: vec![terms::CostPart::ChooseOpponent { filter }],
            },
            ..Self::optional(id, logic::Mana::default())
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::ActionCost;

    #[test]
    fn test_usage() {
        let flashback = ActionCost::mana_only(
            terms::KeywordId("702.34a/flashback"),
            logic::Mana::default(),
            terms::ZoneName::Graveyard,
        );
        assert_eq!(flashback.pay.parts, Vec::<terms::CostPart>::new());
        assert_eq!(flashback.condition, None);
        assert_eq!(flashback.rather_than, Some(terms::MANA_COST));
        assert_eq!(flashback.from, Some(terms::ZoneName::Graveyard));
        let kicker =
            ActionCost::optional(terms::KeywordId("702.33a/kicker"), logic::Mana::default());
        assert_eq!(kicker.rather_than, None);
        assert_eq!(kicker.from, None);
        assert_eq!(kicker.when, terms::AdditionalCostWhen::Announced);
        assert!(!kicker.repeatable);
        let mode_costs = [
            ActionCost::to_choose_all_modes(
                terms::KeywordId("702.42a/entwine"),
                logic::Mana::default(),
                Vec::new(),
            )
            .when,
            ActionCost::for_each_mode_beyond_first(
                terms::KeywordId("702.120a/escalate"),
                logic::Mana::default(),
                Vec::new(),
            )
            .when,
            ActionCost::for_chosen_mode(
                terms::KeywordId("702.172a/spree"),
                logic::Mana::default(),
                Vec::new(),
            )
            .when,
        ];
        assert_eq!(
            mode_costs,
            [
                terms::AdditionalCostWhen::ToChooseAllModes,
                terms::AdditionalCostWhen::ForEachModeBeyondFirst,
                terms::AdditionalCostWhen::ForChosenMode,
            ]
        );
        let true_filter = logic::Filter::from_condition(logic::Condition::True);
        let bargain_cost =
            ActionCost::sacrifice(terms::KeywordId("702.166a/bargain"), true_filter.clone());
        assert_eq!(bargain_cost.pay.mana, logic::Mana::default());
        assert_eq!(
            bargain_cost.pay.parts,
            vec![terms::CostPart::Sacrifice {
                count: 1,
                filter: true_filter.clone()
            }]
        );
        let gift_cost = ActionCost::choose_opponent(terms::KeywordId("702.174a/gift"), true_filter);
        assert_eq!(gift_cost.rather_than, None);
        assert_eq!(
            gift_cost.pay.parts,
            vec![terms::CostPart::ChooseOpponent {
                filter: logic::Filter::from_condition(logic::Condition::True)
            }]
        );
        assert_eq!(flashback.otherwise, None);
    }
}
