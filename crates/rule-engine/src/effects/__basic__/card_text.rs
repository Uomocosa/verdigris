use crate::effects;
use magic_vocabulary::terms;

#[must_use]
pub const fn create(count: u32, definition: effects::TokenDefinition) -> effects::Effect {
    effects::Effect {
        kind: effects::EffectKind::CreateTokens {
            count: terms::Amount::Fixed(count),
            definition,
            enters_tapped: false,
            attacking: None,
        },
        follow_ups: [None, None, None, None],
        then: None,
        duration: effects::Duration::Instant,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
