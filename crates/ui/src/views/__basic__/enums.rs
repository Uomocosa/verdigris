#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    Local,
    Online,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClickPlace {
    Hand,
    Battlefield,
    Stack,
    Button,
    List,
    Portrait,
    CommandZone,
    Pile,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkShape {
    Diamond,
    Square,
    Cross,
}
