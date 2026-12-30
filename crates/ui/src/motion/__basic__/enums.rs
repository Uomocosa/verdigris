#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionLayer {
    Slide(usize),
    Tap(usize),
    Flight(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneKind {
    Library,
    Hand,
    Battlefield,
    Graveyard,
}
