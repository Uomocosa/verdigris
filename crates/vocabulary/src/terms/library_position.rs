/// A specific position in a library.
///
/// Card text names it “on top of” or “on the bottom of” a library (for example Time Ebb and
/// Banishing Stroke). The top card of a library is the first card in its `ZoneContents`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum LibraryPosition {
    Top,
    Bottom,
}

// no test_usage necessary
