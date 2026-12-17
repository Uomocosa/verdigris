/// The kind of value an event argument carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArgKind {
    Entity,
    Entities,
    Player,
    ObjectOrPlayer,
    Amount,
    Event,
    Counter,
}
