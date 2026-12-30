use crate::text_box;

use crate::Change;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub text: String,
    pub is_symbol: bool,
    pub is_italic: bool,
    pub width: f32,
    pub width_before: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParagraphPieces {
    pub hard_lines: Vec<Vec<Piece>>,
    pub change: Change,
    pub is_flavor: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRow {
    pub pieces: Vec<Piece>,
    pub kind: text_box::RowKind,
    pub change: Change,
    pub top: f32,
    pub hard_line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub rows: Vec<LaidRow>,
    pub height: f32,
    pub shift: f32,
    pub under_panel: bool,
    pub centred: bool,
}
