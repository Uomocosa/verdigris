use crate::terms;

/// What applying one replacement effect does to the event (614.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ReplacementOutcome {
    /// 616.1e: the affected player declined an optional replacement; the event happens.
    Declined,
    /// The event becomes the effects of `Then` (614.1a).
    Replaced(terms::Then),
    /// 614.1c/d. The event stays and enters differently; the pipeline repeats (616.1f).
    Modified(terms::EnteringModification),
    /// 615.1/615.6/616.1. The event stays with `amount` damage prevented; the pipeline repeats
    /// (616.1f), and a fully prevented event never happens.
    Prevented(u32),
}

// no test_usage necessary
