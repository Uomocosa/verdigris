use crate::logic;
use crate::terms;
use derive_more::{Deref, From};

/// 120.1.
///
/// Objects can deal damage to battles, creatures, planeswalkers, and players. This is generally
/// detrimental to the object or player that receives that damage. An object that deals damage is
/// the source of that damage.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref, From)]
pub struct DealsDamage(pub terms::Amount);

impl DealsDamage {
    #[must_use]
    pub fn to(self, target: impl Into<logic::Target>) -> logic::Effect {
        let Self(amount) = self;
        let kind = terms::EffectKind::Damage(amount);
        logic::Effect {
            kind,
            follow_ups: [None, None, None, None],
            then: None,
            target: Some(target.into()),
            affected: None,
            duration: terms::Duration::Instant,
            may: None,
            object: None,
        }
    }
}
