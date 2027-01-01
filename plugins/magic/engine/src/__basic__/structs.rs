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
    pub names: Vec<terms::CardName>,
    pub controller: u32,
    pub toughness: Option<i32>,
    pub loyalty: Option<u32>,
    pub world_since: Option<u64>,
    pub tapped: bool,
}
