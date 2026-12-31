use serde::{Deserialize, Serialize};
use verdigris_rule_engine::cards;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManaPoolView {
    pub white: u32,
    pub blue: u32,
    pub black: u32,
    pub red: u32,
    pub green: u32,
    pub colorless: u32,
}

impl From<cards::ManaPool> for ManaPoolView {
    fn from(pool: cards::ManaPool) -> Self {
        Self {
            white: pool.white,
            blue: pool.blue,
            black: pool.black,
            red: pool.red,
            green: pool.green,
            colorless: pool.colorless,
        }
    }
}
