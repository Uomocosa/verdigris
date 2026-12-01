use crate::logic;
use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CounterAmount {
    pub count: u32,
    pub kind: terms::CounterId,
}

#[rustfmt::skip]
impl logic::Gets for CounterAmount {
    fn kind(self) -> terms::EffectKind { terms::EffectKind::Poison(self) }
}

impl std::ops::Mul<terms::CounterId> for u32 {
    type Output = terms::CounterAmount;

    fn mul(self, kind: terms::CounterId) -> terms::CounterAmount {
        terms::CounterAmount { count: self, kind }
    }
}
