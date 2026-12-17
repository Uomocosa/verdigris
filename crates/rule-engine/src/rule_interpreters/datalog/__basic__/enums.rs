#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceScope {
    Card,
    Holder,
    Controller,
    Owner,
}
