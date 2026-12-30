/// 105.1.
///
/// There are five colors in the Magic game: white, blue, black, red, and green.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Color {
    White,
    Blue,
    Black,
    Red,
    Green,
}
