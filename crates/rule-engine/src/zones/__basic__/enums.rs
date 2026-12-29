#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CreatedTokenEntering {
    Entered,
    AlreadyInZone,
    CouldNotEnter,
}
