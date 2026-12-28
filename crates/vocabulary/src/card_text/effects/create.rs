use crate::logic;
use crate::terms;
use derive_more::Deref;

pub trait TokenToCreate {
    fn kind(self, count: terms::Amount) -> terms::EffectKind;
}

impl<F: Fn() -> logic::CardDefinition + Send + Sync + 'static> TokenToCreate for F {
    fn kind(self, count: terms::Amount) -> terms::EffectKind {
        terms::EffectKind::CreateTokens {
            count,
            definition: logic::TokenDefinition::from(self),
            enters_tapped: false,
            attacking: None,
        }
    }
}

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
                attacking: None,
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
        match &mut effect.kind {
            terms::EffectKind::CreateTokens { enters_tapped, .. }
            | terms::EffectKind::CreateCopyTokens { enters_tapped, .. } => {
                *enters_tapped = true;
            }
            _ => {}
        }
        self
    }

    #[must_use]
    pub fn attacking(mut self, player: impl Into<terms::ArgRef>) -> Self {
        let Self(effect) = &mut self;
        match &mut effect.kind {
            terms::EffectKind::CreateTokens { attacking, .. }
            | terms::EffectKind::CreateCopyTokens { attacking, .. } => {
                *attacking = Some(player.into());
            }
            _ => {}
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
pub fn create(count: impl Into<terms::Amount>, token: impl TokenToCreate) -> CreateEffect {
    CreateEffect(logic::Effect::from_kind(token.kind(count.into())))
}
