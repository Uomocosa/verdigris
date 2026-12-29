#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingTopKind {
    Exile,
    Reveal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastCostOrigin {
    Alternative,
    Additional,
    Base,
}
