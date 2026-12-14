use crate::terms;

/// Activating an ability, named in a cost change's event pattern (602.2b).
#[must_use]
pub const fn activate() -> terms::CostPattern {
    terms::CostPattern {
        events: terms::CostEvents::Activate,
        from: None,
    }
}
