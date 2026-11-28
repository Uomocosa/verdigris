#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HappenedRow {
    pub turn: u32,
    pub seq: u32,
    pub event: &'static str,
    pub arg: &'static str,
    pub value: frogmyr::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasRow {
    pub seq: u32,
    pub entity: u64,
    pub characteristic: &'static str,
    pub value: frogmyr::Value,
}
