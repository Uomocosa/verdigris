use crate::logic;
use crate::terms;
use derive_more::{Deref, From};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, From)]
pub struct DealsDamage(pub u32);

impl DealsDamage {
    #[must_use]
    pub fn to(self, target: impl Into<logic::Target>) -> logic::Effect {
        let kind = terms::EffectKind::Damage(*self);
        logic::Effect {
            kind,
            follow_ups: [None, None, None, None],
            target: Some(target.into()),
            affected: None,
            duration: terms::Duration::UntilEndOfTurn,
        }
    }
}
