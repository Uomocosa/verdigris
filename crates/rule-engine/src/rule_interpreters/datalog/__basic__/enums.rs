#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnKind {
    Object,
    Player,
    ObjectOrPlayer,
    Zone,
    AbilityOf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceScope {
    Card,
    Holder,
    Controller,
    Owner,
}
