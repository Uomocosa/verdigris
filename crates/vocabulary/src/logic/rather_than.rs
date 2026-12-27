use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// “You may pay [cost] rather than pay this spell’s mana cost” (118.9).
///
/// An alternative casting cost, written as an ability of the spell (702.76a prowl). Built by
/// `pay(mana).rather_than(MANA_COST)`; `.if_(condition)` adds the condition that
/// must hold for the cost to be offered (601.2b, 601.2f), and `.from(zone)` the zone the
/// spell is cast from for this cost (the caster’s hand unless stated). The enclosing
/// keyword stamps its id onto the cost (`Keyword::abilities`); the builder does not name it.
/// `.with(part)` adds to the cost (702.119a: “paying [cost] and sacrificing a
/// creature”), as `MayPay::with` does for a mana-symbol cost.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RatherThan {
    pub(crate) mana: logic::Cost,
    pub(crate) parts: Vec<terms::CastCostPart>,
    pub(crate) condition: Option<logic::Condition>,
    pub(crate) from: terms::ZoneName,
    /// How the granting ability says this spell is cast (bestowed, transformed or
    /// converted), carried onto the alternative cost it builds.
    pub(crate) form: terms::CastFormKind,
    /// 601.2c: the target this cost's choice requires (702.140a mutate), carried
    /// onto the alternative cost it builds.
    pub(crate) target: Option<Box<logic::Target>>,
}

#[atomic_delegates]
impl RatherThan {
    pub(crate) fn build(self, condition: Option<logic::Condition>) -> terms::Modification {}

    /// More of this cost, paid with it (702.119a: sacrificing a creature). A
    /// `terms::CastCostPart` still converts, for parts that arrive as data (702.138a).
    #[must_use]
    pub fn with(self, part: impl Into<logic::CostExpr>) -> Self {}
}

#[rustfmt::skip]
impl RatherThan {
    /// “if [condition]” (702.76a): the cost is offered only while the condition holds.
    #[must_use]
    pub fn if_(self, condition: logic::Condition) -> terms::Modification { self.build(Some(condition)) }
}

impl RatherThan {
    /// “it becomes a mutating creature spell” (702.140a): the spell cast for this
    /// cost is the mutating form; its target is written with `targets(..)`.
    #[must_use]
    pub const fn mutating(mut self) -> Self {
        self.form = terms::CastFormKind::Mutating;
        self
    }

    /// “… and targets [filter]” (702.140a, 601.2c): choosing this cost makes the
    /// spell require one target matching the filter.
    #[must_use]
    pub fn targets(mut self, filter: impl Into<logic::Filter>) -> Self {
        self.target = Some(Box::new(logic::Target {
            min: 1,
            count: 1,
            filter: filter.into(),
            when: None,
        }));
        self
    }

    /// “cast it bestowed” (702.103a): the spell cast bestowed becomes an Aura enchantment
    /// with enchant creature as it is put on the stack (702.103b).
    #[must_use]
    pub const fn bestowed(mut self) -> Self {
        self.form = terms::CastFormKind::Bestowed;
        self
    }

    /// “cast transformed” (702.146a): the spell is cast with its back face up (712.8c).
    #[must_use]
    pub const fn transformed(mut self) -> Self {
        self.form = terms::CastFormKind::Transformed;
        self
    }

    /// “cast converted” (702.162a): the spell is cast with its back face up (712.8c).
    #[must_use]
    pub const fn converted(mut self) -> Self {
        self.form = terms::CastFormKind::Converted;
        self
    }

    /// The zone this cost casts the spell from (702.34a flashback: the graveyard).
    #[must_use]
    pub fn from(mut self, zone: impl Into<terms::ZoneName>) -> Self {
        self.from = zone.into();
        self
    }
}

impl From<RatherThan> for terms::Modification {
    fn from(cost: RatherThan) -> Self {
        cost.build(None)
    }
}
