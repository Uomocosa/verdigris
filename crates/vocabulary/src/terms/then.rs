use crate::logic;

/// The effects that follow an effect in card text. This is the one representation used by both
/// 608.2 resolution and hook / replacement follow-ups.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Then {
    Effects(Vec<logic::Effect>),
}

impl From<Vec<logic::Effect>> for Then {
    fn from(effects: Vec<logic::Effect>) -> Self {
        Self::Effects(effects)
    }
}

impl From<logic::Effect> for Then {
    fn from(effect: logic::Effect) -> Self {
        Self::Effects(vec![effect])
    }
}
