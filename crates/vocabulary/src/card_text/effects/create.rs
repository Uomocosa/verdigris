use crate::logic;
use crate::terms;
use derive_more::Deref;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct CreateEffect(logic::Effect);

impl CreateEffect {
    #[must_use]
    pub const fn of(count: terms::Amount, definition: logic::TokenDefinition) -> Self {
        Self(logic::Effect {
            kind: terms::EffectKind::CreateTokens {
                count,
                definition,
                enters_tapped: false,
            },
            follow_ups: [None, None, None, None],
            then: None,
            duration: terms::Duration::Instant,
            target: None,
            affected: None,
            may: None,
            object: None,
        })
    }

    #[must_use]
    pub const fn tapped(mut self) -> Self {
        let Self(effect) = &mut self;
        if let terms::EffectKind::CreateTokens { enters_tapped, .. } = &mut effect.kind {
            *enters_tapped = true;
        }
        self
    }

    #[must_use]
    pub fn affected_by(self, affected: impl Into<terms::Subject>) -> Self {
        Self((*self).clone().affected_by(affected))
    }

    #[must_use]
    pub fn then<R: Into<logic::Effect>>(
        self,
        follow_up: impl FnOnce(logic::Created) -> R,
    ) -> logic::Effect {
        let effect = (*self).clone();
        logic::Effect {
            then: Some(Box::new(follow_up(logic::Created).into())),
            ..effect
        }
    }
}

#[rustfmt::skip]
impl From<CreateEffect> for logic::Effect {
    fn from(effect: CreateEffect) -> Self { (*effect).clone() }
}

#[must_use]
pub fn create(
    count: impl Into<terms::Amount>,
    token: fn() -> logic::CardDefinition,
) -> CreateEffect {
    CreateEffect::of(count.into(), logic::TokenDefinition::from(token))
}
