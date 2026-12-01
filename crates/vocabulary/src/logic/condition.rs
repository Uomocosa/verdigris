use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// A question asked of game state by an ability or a restriction.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Condition {
    Has(logic::ComponentRef),
    HasKeyword(terms::KeywordId),
    PointsTo(logic::ComponentRef, terms::ArgRef),
    Is(terms::ArgRef),
    CardType(terms::CardType),
    Color(terms::Color),
    Subtype(terms::SubtypeId),
    Supertype(terms::Supertype),
    Spell,
    ControlledBy(logic::Players),
    OwnedBy(logic::Players),
    Enchanted,
    Characteristic(terms::Characteristic, logic::Comparison),
    PlayerValue(terms::PlayerQuantity, logic::Comparison),
    Of(terms::ArgRef, Box<Self>),
    Each(logic::Players, Box<Self>),
    AnyPlayer(logic::Players, Box<Self>),
    All(Vec<Self>),
    Any(Vec<Self>),
    Not(Box<Self>),
    True,
    InZone(terms::Zone, terms::ArgRef),
    StepIs(logic::Step),
    StackEmpty,
    ActivePlayer(terms::ArgRef),
    HasPriority(terms::ArgRef),
    ArgAmount(terms::ArgId, logic::Comparison),
    ArgAtLeastRemainingToughness(terms::ArgId),
    Count(terms::ArgId, logic::Comparison),
    CausedBy(terms::EventId),
    Happened(logic::EventPattern, terms::Window),
    LandPlayAvailable(terms::ArgRef),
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

#[atomic_delegates]
impl Condition {
    #[must_use]
    pub fn bind<E: logic::event_args::EventArgs>(&self, event: &E) -> Self {}
}

impl Condition {
    #[must_use]
    pub fn of(self, who: impl Into<terms::Subject>) -> Self {
        match who.into() {
            terms::Subject::One(reference) => Self::Of(reference, Box::new(self)),
            terms::Subject::Each(set) => Self::Each(set, Box::new(self)),
            terms::Subject::An(set) => Self::AnyPlayer(set, Box::new(self)),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::Condition;

    #[test]
    fn test_usage() {
        let tapped = card_text::has::<terms::Tapped>();
        assert_eq!(
            tapped,
            logic::Condition::Has(logic::ComponentRef::of::<terms::Tapped>())
        );
        let combined = tapped.clone() & Condition::True;
        assert_eq!(combined, Condition::All(vec![tapped, Condition::True]));
    }
}
