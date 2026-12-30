#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Credits {
    pub rarity: Option<char>,
    pub collector_number: String,
    pub set_code: String,
    pub artist: String,
    pub year: u32,
}
