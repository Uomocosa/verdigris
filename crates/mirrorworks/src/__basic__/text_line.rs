use crate::Change;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TextLine {
    pub words: String,
    pub change: Change,
}
