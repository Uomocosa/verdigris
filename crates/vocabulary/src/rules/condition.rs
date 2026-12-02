use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::traits::to_datalog::ToDatalog;

use crate::cards;
use crate::keywords;
use crate::rules;
use crate::turns;
use crate::zones;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Condition {
    Has(rules::ComponentRef),
    HasKeyword(keywords::KeywordId),
    PointsTo(rules::ComponentRef, rules::ArgRef),
    Is(rules::ArgRef),
    CardType(cards::CardType),
    Color(cards::Color),
    Subtype(cards::SubtypeId),
    Supertype(cards::Supertype),
    Spell,
    ControlledBy(rules::Players),
    OwnedBy(rules::Players),
    Enchanted,
    Characteristic(rules::Characteristic, rules::Comparison),
    PlayerValue(rules::PlayerQuantity, rules::Comparison),
    Of(rules::ArgRef, Box<Self>),
    Each(rules::Players, Box<Self>),
    AnyPlayer(rules::Players, Box<Self>),
    All(Vec<Self>),
    Any(Vec<Self>),
    Not(Box<Self>),
    True,
    InZone(zones::Zone, rules::ArgRef),
    StepIs(turns::Step),
    StackEmpty,
    ActivePlayer(rules::ArgRef),
    HasPriority(rules::ArgRef),
    ArgAmount(rules::ArgId, rules::Comparison),
    ArgAtLeastRemainingToughness(rules::ArgId),
    Count(rules::ArgId, rules::Comparison),
    CausedBy(rules::EventId),
    Happened(rules::EventPattern, rules::Window),
    LandPlayAvailable(rules::ArgRef),
}

#[rustfmt::skip]
impl std::ops::Not for Condition {
    type Output = Self;
    fn not(self) -> Self { Self::Not(Box::new(self)) }
}

impl std::ops::BitAnd for Condition {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        let mut conjuncts = match self {
            Self::All(conjuncts) => conjuncts,
            single => vec![single],
        };
        match rhs {
            Self::All(others) => conjuncts.extend(others),
            single => conjuncts.push(single),
        }
        Self::All(conjuncts)
    }
}

impl std::ops::BitOr for Condition {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        let mut disjuncts = match self {
            Self::Any(disjuncts) => disjuncts,
            single => vec![single],
        };
        match rhs {
            Self::Any(others) => disjuncts.extend(others),
            single => disjuncts.push(single),
        }
        Self::Any(disjuncts)
    }
}

impl ToDatalog for Condition {
    type Output = Vec<Literal>;

    #[atomic_delegate(Condition, ToDatalog)]
    fn to_datalog(&self, scope: &mut Scope) -> Result<Self::Output, EngineError> {}
}

#[atomic_delegates]
impl Condition {
    #[must_use]
    pub fn bind<E: rules::traits::event_args::EventArgs>(&self, event: &E) -> Self {}

    pub fn to_datalog_as(
        &self,
        scope: &mut Scope,
        subject: Term,
    ) -> Result<Vec<Literal>, EngineError> {
    }

    pub fn to_datalog_holds(&self, scope: &mut Scope, subject: Term) -> Result<Atom, EngineError> {}
}

impl Condition {
    #[must_use]
    pub fn of(self, who: impl Into<rules::Subject>) -> Self {
        match who.into() {
            rules::Subject::One(reference) => Self::Of(reference, Box::new(self)),
            rules::Subject::Each(set) => Self::Each(set, Box::new(self)),
            rules::Subject::An(set) => Self::AnyPlayer(set, Box::new(self)),
        }
    }
}

#[atomic_delegates]
impl Condition {
    pub(crate) fn not_to_datalog(
        &self,
        scope: &mut Scope,
        subject: Term,
    ) -> Result<Vec<Literal>, EngineError> {
    }

    pub(crate) fn supported(&self, scope: &mut Scope, subject: Term) -> Option<Vec<Literal>> {}

    pub(crate) fn unsupported(&self) -> Result<Vec<Literal>, EngineError> {}
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::rules;

    use super::Condition;

    #[test]
    fn test_usage() {
        let tapped = rules::has::<cards::Tapped>();
        assert_eq!(
            tapped,
            rules::Condition::Has(rules::ComponentRef::of::<cards::Tapped>())
        );
        let combined = tapped.clone() & Condition::True;
        assert_eq!(combined, Condition::All(vec![tapped, Condition::True]));
    }
}
