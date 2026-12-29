use crate::logic;
use crate::terms;
use derive_more::Deref;

#[must_use]
pub fn lose_life(amount: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::LoseLife(amount.into()),
        follow_ups: [None, None, None, None],
        then: None,
        duration: terms::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct LoseLifeEffect(logic::Effect);

impl LoseLifeEffect {
    #[must_use]
    pub fn affected_by(self, affected: impl Into<terms::Subject>) -> Self {
        Self((*self).clone().affected_by(affected))
    }

    #[must_use]
    pub fn then<R: Into<logic::Effect>>(
        self,
        follow_up: impl FnOnce(logic::LifeLost) -> R,
    ) -> logic::Effect {
        logic::Effect {
            then: Some(Box::new(follow_up(logic::LifeLost).into())),
            ..(*self).clone()
        }
    }
}

impl From<logic::Effect> for LoseLifeEffect {
    fn from(effect: logic::Effect) -> Self {
        Self(effect)
    }
}

impl From<LoseLifeEffect> for logic::Effect {
    fn from(effect: LoseLifeEffect) -> Self {
        (*effect).clone()
    }
}

impl From<LoseLifeEffect> for terms::Then {
    fn from(effect: LoseLifeEffect) -> Self {
        logic::Effect::from(effect).into()
    }
}

#[rustfmt::skip]
impl<H> FnOnce<(H,)> for LoseLifeEffect {
    type Output = logic::Effect;

    extern "rust-call" fn call_once(self, _roles: (H,)) -> Self::Output {
        self.into()
    }
}

impl std::ops::BitAnd<logic::Effect> for LoseLifeEffect {
    type Output = logic::Effect;

    fn bitand(self, next: logic::Effect) -> logic::Effect {
        logic::Effect::from(self) & next
    }
}

impl std::ops::BitAnd<Self> for LoseLifeEffect {
    type Output = logic::Effect;

    fn bitand(self, next: Self) -> logic::Effect {
        logic::Effect::from(self) & logic::Effect::from(next)
    }
}

impl std::ops::BitAnd<LoseLifeEffect> for logic::Effect {
    type Output = Self;

    fn bitand(self, next: LoseLifeEffect) -> Self {
        self & Self::from(next)
    }
}
