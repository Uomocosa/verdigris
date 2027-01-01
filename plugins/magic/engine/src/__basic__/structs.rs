use magic_vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PlayerSnapshot {
    pub handle: u32,
    pub life: i32,
    pub counters: Vec<(terms::CounterId, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ObjectSnapshot {
    pub handle: u32,
    pub toughness: Option<i32>,
    pub tapped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Permanent {
    pub handle: u32,
    pub names: Vec<terms::CardName>,
    pub controller: u32,
    pub owner: u32,
    pub face_down: bool,
    pub types: Vec<terms::CardType>,
    pub supertypes: Vec<terms::Supertype>,
    pub subtypes: Vec<terms::SubtypeId>,
    pub colors: Vec<terms::Color>,
    pub keywords: Vec<terms::KeywordId>,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    pub loyalty: Option<u32>,
    pub world_since: Option<u64>,
}
