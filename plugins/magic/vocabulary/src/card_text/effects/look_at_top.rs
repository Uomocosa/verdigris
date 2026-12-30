use crate::logic;
use crate::terms;
use derive_more::Deref;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct LookAtTopEffect(logic::Effect);

impl LookAtTopEffect {
    #[must_use]
    pub fn then<R: Into<logic::Effect>>(
        self,
        follow_up: impl FnOnce(logic::Looked) -> R,
    ) -> logic::Effect {
        let Self(mut effect) = self;
        if let terms::EffectKind::LookAtTop { then, .. } = &mut effect.kind {
            *then = Some(Box::new(follow_up(logic::Looked).into()));
        }
        effect
    }
}

#[rustfmt::skip]
impl From<LookAtTopEffect> for logic::Effect {
    fn from(effect: LookAtTopEffect) -> Self { (*effect).clone() }
}

#[must_use]
pub fn look_at_top(count: i32, zone: impl Into<terms::Zone>) -> LookAtTopEffect {
    LookAtTopEffect(logic::Effect {
        kind: terms::EffectKind::LookAtTop {
            count: u32::try_from(count).unwrap_or_default(),
            zone: zone.into(),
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
