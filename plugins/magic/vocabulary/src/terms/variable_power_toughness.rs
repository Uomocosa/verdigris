use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;

/// A power/toughness change whose amounts are resolved when the effect applies, such as rampage
/// (702.23a): "+N/+N for each creature blocking it beyond the first".
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VariablePowerToughness {
    pub power: terms::Amount,
    pub toughness: terms::Amount,
}

/// `count(..) * pt!(+1, +1)` as written in a keyword (702.121a melee: “it gets +1/+1 …
/// for each opponent you attacked with a creature this combat”): the counted quantity
/// times the printed power/toughness change, read when the effect applies (608.2h).
impl std::ops::Mul<terms::PowerToughness> for terms::Amount {
    type Output = VariablePowerToughness;

    fn mul(self, pt: terms::PowerToughness) -> VariablePowerToughness {
        let scaled = |amount: Self, factor: i32| match factor {
            1 => amount,
            0 => Self::Fixed(0),
            factor => Self::Times(terms::KeywordAmount(factor), Box::new(amount)),
        };
        VariablePowerToughness {
            power: scaled(self.clone(), pt.power),
            toughness: scaled(self, pt.toughness),
        }
    }
}

impl std::ops::Mul<terms::PowerToughness> for terms::Count {
    type Output = VariablePowerToughness;

    fn mul(self, pt: terms::PowerToughness) -> VariablePowerToughness {
        terms::Amount::from(self) * pt
    }
}

impl logic::Gets for VariablePowerToughness {
    type Output = logic::Lasting;

    #[atomic_delegate(VariablePowerToughness, Gets)]
    fn kind(self) -> terms::EffectKind {}

    fn build(effect: logic::Effect) -> Self::Output {
        logic::Lasting::from(effect)
    }
}
