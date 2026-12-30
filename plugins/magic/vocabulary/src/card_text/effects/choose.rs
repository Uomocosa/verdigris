use crate::events;
use crate::logic;
use crate::terms;
use derive_more::Deref;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct ChooseEffect(logic::Effect);

impl ChooseEffect {
    #[must_use]
    pub fn for_(self, purpose: terms::ChoiceId) -> Self {
        let Self(mut effect) = self;
        if let terms::EffectKind::Choose { purpose: held, .. } = &mut effect.kind {
            *held = purpose;
        }
        Self(effect)
    }

    #[must_use]
    pub fn then<R: Into<logic::Effect>>(
        self,
        follow_up: impl FnOnce(logic::Chosen) -> R,
    ) -> logic::Effect {
        let effect = (*self).clone();
        logic::Effect {
            then: Some(Box::new(follow_up(logic::Chosen).into())),
            ..effect
        }
    }
}

#[rustfmt::skip]
impl From<ChooseEffect> for logic::Effect {
    fn from(effect: ChooseEffect) -> Self { (*effect).clone() }
}

#[must_use]
pub fn choose(count: impl Into<terms::Amount>, filter: impl Into<logic::Filter>) -> ChooseEffect {
    ChooseEffect(logic::Effect {
        kind: terms::EffectKind::Choose {
            count: count.into(),
            filter: filter.into(),
            purpose: events::CHOOSE_OBJECTS,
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
