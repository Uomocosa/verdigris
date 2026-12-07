use crate::terms;

/// What applying one replacement effect does to the event (614.1).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ReplacementOutcome {
    /// 614.1a. The event becomes the effects of `Then`.
    Replaced(terms::Then),
    /// 614.1c/d. The event stays and enters differently; the pipeline repeats (616.1f).
    Modified(terms::EnteringModification),
}

// no test_usage necessary
