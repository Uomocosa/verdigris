use crate::CardSnapshot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Landscape,
    Portrait,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldRow {
    Creatures,
    Lands,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorizontalAnchor {
    Left,
    Centre,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerticalAnchor {
    Top,
    Centre,
    Bottom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldSlot {
    Single(CardSnapshot),
    Group { top: CardSnapshot, count: usize },
}
