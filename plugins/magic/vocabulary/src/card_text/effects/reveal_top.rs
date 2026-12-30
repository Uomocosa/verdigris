use crate::logic;
use crate::terms;
use derive_more::Deref;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct RevealTopEffect(logic::Effect);

impl RevealTopEffect {
    #[must_use]
    pub fn matching(self, filter: impl Into<logic::Filter>) -> Self {
        let Self(mut effect) = self;
        if let terms::EffectKind::RevealTop { filter: held, .. } = &mut effect.kind {
            *held = Some(filter.into());
        }
        Self(effect)
    }

    #[must_use]
    pub fn then<R: Into<logic::Effect>>(
        self,
        follow_up: impl FnOnce(logic::Revealed) -> R,
    ) -> logic::Effect {
        let Self(mut effect) = self;
        if let terms::EffectKind::RevealTop { then, .. } = &mut effect.kind {
            *then = Some(Box::new(follow_up(logic::Revealed).into()));
        }
        effect
    }
}

#[rustfmt::skip]
impl From<RevealTopEffect> for logic::Effect {
    fn from(effect: RevealTopEffect) -> Self { (*effect).clone() }
}

#[must_use]
pub fn reveal_top(count: i32, zone: impl Into<terms::Zone>) -> RevealTopEffect {
    RevealTopEffect(logic::Effect {
        kind: terms::EffectKind::RevealTop {
            count: u32::try_from(count).unwrap_or_default(),
            zone: zone.into(),
            filter: None,
            then: None,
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
