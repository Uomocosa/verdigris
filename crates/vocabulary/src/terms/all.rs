use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

/// Every object or player matching a filter.
#[derive(Debug, Clone, PartialEq, Eq, Deref)]
pub struct All(pub logic::Filter);

/// 601.2f, 602.2b. A cost change that has not named its event yet.
///
/// The set is chosen by `.to(..)`, so a half-built cost change is not a `Continuous` and
/// cannot stand where an ability goes until the event is named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostChange {
    pub all: terms::All,
    pub change: terms::Change,
}

#[atomic_delegates]
impl All {
    #[must_use]
    pub fn gain(&self, ability: impl Into<logic::Ability>) -> terms::Continuous {}

    #[must_use]
    pub fn get_pt(&self, power: i32, toughness: i32) -> terms::Continuous {}

    /// 613.1d Layer 4: Type-changing effects are applied. These include effects that change
    /// an object’s card type, subtype, and/or supertype.
    ///
    /// "... becomes ..." / "in addition to its other types": the objects gain the given
    /// types and subtypes. `retention` is 205.1b's case for prior types and subtypes:
    /// `RetainAll` ("in addition to its other types", "becomes an artifact creature") or
    /// `ReplaceCreatureSubtypes` ("becomes a [creature type] artifact creature").
    #[must_use]
    pub fn becomes_types(
        &self,
        types: impl IntoIterator<Item = terms::CardType>,
        subtypes: impl IntoIterator<Item = terms::SubtypeId>,
        retention: terms::BecomeTypesRetention,
    ) -> terms::Continuous {
    }

    /// 613.4b Layer 7b: Effects that set power and/or toughness to a specific number or
    /// value are applied. Effects that refer to the base power and/or toughness of a
    /// creature apply in this layer.
    ///
    /// "... becomes a 0/0 ...": set base power and toughness.
    #[must_use]
    pub fn set_power_toughness(&self, power: i32, toughness: i32) -> terms::Continuous {}

    #[must_use]
    pub fn lose(&self, keyword: logic::Keyword) -> terms::Continuous {}

    #[must_use]
    pub fn attack_as_though_it_had_haste(&self) -> terms::Continuous {}

    #[must_use]
    pub fn cast_spells_as_though_they_had_flash(&self) -> terms::Continuous {}

    #[must_use]
    pub fn must_attack(&self) -> terms::Continuous {}

    #[must_use]
    pub fn must_block(&self) -> terms::Continuous {}

    #[must_use]
    pub fn attack_without_tapping(&self) -> terms::Continuous {}

    #[must_use]
    pub fn cant_lose_the_game(&self) -> terms::Continuous {}

    #[must_use]
    pub fn cant<E: logic::event::Event>(
        &self,
        subject: impl logic::CantSubject<E>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn cant_win_the_game(&self) -> terms::Continuous {}

    #[must_use]
    pub fn dont_lose_unspent_mana(&self) -> terms::Continuous {}

    #[must_use]
    pub fn tap_when_attacking(&self) -> terms::Continuous {}

    #[must_use]
    pub fn as_though(
        &self,
        restriction: logic::RestrictionId,
        holder: impl Into<terms::ArgRef>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn allow(
        &self,
        restriction: logic::RestrictionId,
        alternative: logic::Condition,
        holder: impl Into<terms::ArgRef>,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn restriction<E: logic::event::Event>(
        &self,
        holder: impl Into<terms::ArgRef>,
        requirement: logic::Condition,
    ) -> terms::Continuous {
    }

    #[must_use]
    pub fn requirement<E: logic::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn skip<E: logic::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn perform<E: logic::event::Event>(&self) -> terms::Continuous {}

    #[must_use]
    pub fn enter_tapped(&self) -> terms::Continuous {}

    #[must_use]
    pub fn play_lands_from(&self, zone: terms::Zone) -> terms::Continuous {}

    #[must_use]
    pub fn no_maximum_hand_size(&self) -> terms::Continuous {}

    #[must_use]
    pub fn play_additional_lands(&self, count: u32) -> terms::Continuous {}

    #[must_use]
    pub fn can_block_an_additional_creature(&self) -> terms::Continuous {}

    #[must_use]
    pub fn limit_draws_per_turn(&self, count: u32) -> terms::Continuous {}

    /// 601.2f, 602.2b. "... costs {1} more ...": name the event with `.to(..)`.
    #[must_use]
    pub fn costs_more(&self, amount: impl Into<terms::CostAmount>) -> terms::CostChange {}

    /// 601.2f, 118.7, 702.41a. "... costs {1} less ...": name the event with `.to(..)`.
    #[must_use]
    pub fn costs_less(&self, amount: impl Into<terms::CostAmount>) -> terms::CostChange {}
}

#[rustfmt::skip]
impl All {
    /// "... are considered to [definition]": the definition also holds for every object the
    /// filter matches, on the definition's own events (`ATTACK_ALONE` -> `Attack`).
    #[must_use]
    pub fn counts_as(&self, definition: impl Into<logic::Definition>) -> terms::Continuous { terms::Continuous::new(self, definition.into().widened(logic::Condition::True)) }
}

#[rustfmt::skip]
impl CostChange {
    /// Name the event or events this cost change applies to: "to cast", "to activate",
    /// or both (`cast() | activate()`); a cast may be narrowed by origin zone.
    #[must_use]
    pub fn to(&self, pattern: terms::CostPattern) -> terms::Continuous { terms::Continuous::new(&self.all, terms::Modification::Rule(terms::RuleChange { target: terms::Target::CostPattern(pattern), change: self.change.clone() })) }
}
