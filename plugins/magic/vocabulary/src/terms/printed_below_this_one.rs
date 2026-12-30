use crate::logic;
use crate::terms;

/// "the non-backup abilities of this creature printed below this one" (702.165a).
///
/// The data word backup's effect gains; the engine replaces it with that list
/// (excepting backup) when it expands backup from the object's current text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PrintedBelowThisOne;

/// The non-backup abilities printed below this one (702.165a), to be gained.
pub const PRINTED_BELOW_THIS_ONE: PrintedBelowThisOne = PrintedBelowThisOne;

impl logic::Gains for PrintedBelowThisOne {
    fn gain_kind(self) -> terms::EffectKind {
        let layered = terms::Layered::GainAbilitiesPrintedBelow;
        terms::EffectKind::ApplyModification(terms::Modification::Characteristic(layered))
    }
}
