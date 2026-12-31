use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct PrintedCard {
    pub oracle_text: String,
    pub flavor_text: Option<String>,
    pub collector_number: String,
    pub set_code: String,
    #[serde(default)]
    pub rarity: String,
    pub artist: Option<String>,
    pub year: u32,
    pub set_symbol_svg: Option<String>,
}

pub struct FetchedCardImage {
    pub id: String,
    pub artist: Option<String>,
    pub printed: Option<PrintedCard>,
    pub art_crop: Vec<u8>,
}
