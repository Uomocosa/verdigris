use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredSeat {
    pub code: String,
    pub seat: u32,
    pub token: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PageElement {
    pub name: String,
    pub place: String,
    pub card: Option<u64>,
    pub owner: Option<String>,
    pub is_tapped: bool,
    pub is_attacking: bool,
    pub can_act: bool,
    pub rect: Option<[f32; 4]>,
    pub action: Option<String>,
    pub index: Option<u32>,
    pub code: Option<String>,
    pub data_name: Option<String>,
}
