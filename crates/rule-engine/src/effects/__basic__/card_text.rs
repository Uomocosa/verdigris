use crate::effects;

#[must_use]
pub const fn creates(count: u32, definition: effects::TokenDefinition) -> effects::Effect {
    effects::Effect {
        kind: effects::EffectKind::CreateTokens { count, definition },
        follow_ups: [None, None, None, None],
        duration: effects::Duration::UntilEndOfTurn,
        target: None,
        affected: None,
        may: None,
        object: None,
    }
}
