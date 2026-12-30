use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneCards {
    pub owner: Option<sdk::PlayerId>,
    pub kind: sdk::ZoneKind,
    pub cards: Vec<sdk::CardId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermanentInfo {
    pub card: sdk::CardId,
    pub controller: sdk::PlayerId,
    pub name: String,
    pub legendary: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub player: sdk::PlayerId,
    pub among: Vec<sdk::CardId>,
    pub chosen: sdk::CardId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub player: sdk::PlayerId,
    pub count: u32,
    pub among: Vec<sdk::CardId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventEntry {
    pub phase: sdk::Phase,
    pub data: sdk::EventData,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedArg {
    pub name: String,
    pub value: sdk::ArgValue,
}
