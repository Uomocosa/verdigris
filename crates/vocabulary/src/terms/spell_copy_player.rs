/// Whose control copies of a spell are put under (707.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpellCopyPlayer {
    /// The controller of the resolving spell or ability (702.40a/702.69a).
    Controller,
    /// An opponent chosen while the effect resolves (702.144a).
    ChosenOpponent,
}
