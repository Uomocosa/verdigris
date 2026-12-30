#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Change {
    Printed,
    Gained,
    Lost,
    Raised,
    Lowered,
}
