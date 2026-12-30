#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionKind {
    Play,
    Tap,
    Destroy,
    Draw,
    Pulse,
    Life,
    Land,
}
