use atomic_delegate_macros::atomic_delegates;
use serde::{Deserialize, Serialize};
use verdigris_rule_engine::cards;

use crate::{CardSnapshot, CardVisibility, CounterSnapshot, ManaCostSymbol};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardView {
    pub id: u64,
    pub origin_id: u64,
    pub visibility: CardVisibility,
    pub name: Option<String>,
    pub type_line: Option<String>,
    pub current_type_line: Option<String>,
    pub power_toughness: Option<cards::PowerToughness>,
    pub mana_cost: Option<Vec<ManaCostSymbol>>,
    pub cost_now: Option<Vec<ManaCostSymbol>>,
    pub colors: Vec<cards::Color>,
    pub keywords: Vec<String>,
    pub counters: Vec<CounterSnapshot>,
    pub is_tapped: bool,
    pub is_playable: bool,
    pub attacking_seat: Option<u32>,
    pub blocking_id: Option<u64>,
}

#[atomic_delegates]
impl From<&CardSnapshot> for CardView {
    fn from(card: &CardSnapshot) -> Self {}
}
