use crate::terms;

/// Casting a spell, named in a cost change's event pattern (601.2f).
#[must_use]
pub const fn cast() -> terms::CostPattern {
    terms::CostPattern {
        events: terms::CostEvents::Cast,
        from: None,
    }
}
