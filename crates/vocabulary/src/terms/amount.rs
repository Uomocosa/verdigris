use crate::terms;
use derive_more::From;

/// A quantity that is fixed, read from an event argument, or read from an object's characteristic
/// when the effect is applied (608.2h).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, From)]
pub enum Amount {
    Fixed(u32),
    FromArg(terms::ArgId),
    Characteristic(terms::CharacteristicOf),
}

impl From<terms::KeywordAmount> for Amount {
    fn from(amount: terms::KeywordAmount) -> Self {
        Self::Fixed(u32::try_from(*amount).unwrap_or_default())
    }
}
