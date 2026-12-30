use crate::sdk;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ZoneKind {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Exile,
    Stack,
    Command,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    PutInGraveyard { card: sdk::CardId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Resolving,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventData {
    Mill(sdk::MillInstruction),
}
