use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct PageElement {
    pub name: String,
    pub place: String,
    pub card: Option<u64>,
    pub owner: Option<String>,
    #[serde(default)]
    pub tapped: bool,
    #[serde(default)]
    pub attacking: bool,
    #[serde(default)]
    pub can_act: bool,
    #[serde(default)]
    pub rect: Option<[f64; 4]>,
}
