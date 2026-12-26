use crate::logic;
use crate::terms;

impl logic::Effect {
    #[must_use]
    pub fn if_(self, when: impl Into<logic::Condition>) -> Self {
        let when = when.into();
        let Self {
            kind,
            follow_ups,
            then,
            target,
            affected,
            duration,
            may,
            object,
        } = self;
        let conditional = |kind: terms::EffectKind| terms::EffectKind::Conditional {
            when: when.clone(),
            then: Box::new(kind),
            otherwise: Box::new(terms::EffectKind::Nothing),
        };
        Self {
            kind: conditional(kind),
            follow_ups: follow_ups.map(|follow_up| follow_up.map(conditional)),
            then: then.map(|after| Box::new((*after).if_(when))),
            target,
            affected,
            duration,
            may,
            object,
        }
    }
}
