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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Destination {
    Graveyard,
    Exile,
    Command,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    PutIntoZone {
        card: sdk::CardId,
        zone: sdk::Destination,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Attempt,
    Resolve,
    Did,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgValue {
    Card(sdk::CardId),
    Cards(Vec<sdk::CardId>),
    Player(sdk::PlayerId),
    ObjectOrPlayer(Box<sdk::ObjectOrPlayer>),
    Amount(u32),
    Event(String),
    Counter(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectOrPlayer {
    Card(sdk::CardId),
    Player(sdk::PlayerId),
}
