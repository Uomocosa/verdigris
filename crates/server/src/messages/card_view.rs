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
    pub printed_power_toughness: Option<cards::PowerToughness>,
    pub gained_keywords: Vec<String>,
    pub lost_keywords: Vec<String>,
    pub mana_cost: Option<Vec<ManaCostSymbol>>,
    pub cost_now: Option<Vec<ManaCostSymbol>>,
    pub colors: Vec<cards::Color>,
    pub keywords: Vec<String>,
    pub counters: Vec<CounterSnapshot>,
    pub flags: u32,
    pub attacking_seat: Option<u32>,
    pub blocking_id: Option<u64>,
}

#[atomic_delegates]
impl From<&CardSnapshot> for CardView {
    fn from(card: &CardSnapshot) -> Self {}
}

#[atomic_delegates]
impl CardView {
    #[must_use]
    pub fn is_buffed(&self) -> bool {}

    #[must_use]
    pub fn is_weakened(&self) -> bool {}
}

#[rustfmt::skip]
impl CardView {
    pub const IS_TAPPED: u32 = 1;
    pub const IS_PLAYABLE: u32 = 2;
    pub const HAS_MANA_ABILITY: u32 = 4;
    pub const LOST_ALL_ABILITIES: u32 = 8;
    pub const IS_SELECTED: u32 = 16;
    pub const IS_DIMMED: u32 = 32;
    pub const IS_LIFTED: u32 = 64;
    #[must_use] pub const fn is_tapped(&self) -> bool { self.flags & Self::IS_TAPPED != 0 }
    #[must_use] pub const fn is_playable(&self) -> bool { self.flags & Self::IS_PLAYABLE != 0 }
    #[must_use] pub const fn has_mana_ability(&self) -> bool { self.flags & Self::HAS_MANA_ABILITY != 0 }
    #[must_use] pub const fn lost_all_abilities(&self) -> bool { self.flags & Self::LOST_ALL_ABILITIES != 0 }
    #[must_use] pub const fn is_selected(&self) -> bool { self.flags & Self::IS_SELECTED != 0 }
    #[must_use] pub const fn is_dimmed(&self) -> bool { self.flags & Self::IS_DIMMED != 0 }
    #[must_use] pub const fn is_lifted(&self) -> bool { self.flags & Self::IS_LIFTED != 0 }
    #[must_use] pub fn is_land(&self) -> bool { self.has_type_word("Land") }
    #[must_use] pub fn is_creature(&self) -> bool { self.has_type_word("Creature") }
    #[must_use] pub fn is_instant(&self) -> bool { self.has_type_word("Instant") }
    #[must_use] pub fn name(&self) -> &str { self.name.as_deref().unwrap_or("") }
    #[must_use] pub fn type_line(&self) -> &str { self.type_line.as_deref().unwrap_or("") }
    #[must_use] pub fn current_type_line(&self) -> &str { self.current_type_line.as_deref().unwrap_or("") }
    #[must_use] pub fn mana_cost(&self) -> &[ManaCostSymbol] { self.mana_cost.as_deref().unwrap_or(&[]) }
    #[must_use] pub fn cost_now(&self) -> &[ManaCostSymbol] { self.cost_now.as_deref().unwrap_or(&[]) }
}

impl CardView {
    pub(crate) fn has_type_word(&self, word: &str) -> bool {
        let line = if self.current_type_line.is_some() {
            self.current_type_line()
        } else {
            self.type_line()
        };
        let types = line.split('\u{2014}').next().unwrap_or(line);
        types.split_whitespace().any(|part| part == word)
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards;

    use crate::{CardView, CardVisibility, CounterSnapshot};

    #[test]
    fn test_usage() {
        fn bears(power: i32, toughness: i32) -> CardView {
            CardView {
                id: 7,
                origin_id: 7,
                visibility: CardVisibility::Front,
                name: Some("Grizzly Bears".to_owned()),
                type_line: Some("Creature — Bear".to_owned()),
                current_type_line: Some("Creature — Bear".to_owned()),
                power_toughness: Some(cards::PowerToughness { power, toughness }),
                printed_power_toughness: Some(cards::PowerToughness {
                    power: 2,
                    toughness: 2,
                }),
                gained_keywords: Vec::new(),
                lost_keywords: Vec::new(),
                mana_cost: None,
                cost_now: None,
                colors: vec![cards::Color::Green],
                keywords: Vec::new(),
                counters: vec![CounterSnapshot {
                    label: "+1/+1".to_owned(),
                    amount: 2,
                }],
                flags: 0,
                attacking_seat: None,
                blocking_id: None,
            }
        }

        let plain = bears(2, 2);
        assert_eq!(plain.name(), "Grizzly Bears");
        assert_eq!(plain.type_line(), "Creature — Bear");
        assert_eq!(plain.current_type_line(), "Creature — Bear");
        assert!(!plain.is_buffed());
        assert!(!plain.is_weakened());
        assert!(plain.is_creature());
        assert!(!plain.is_land());
        assert!(!plain.is_instant());
        assert!(!plain.is_tapped());
        assert!(bears(3, 2).is_buffed());
        assert!(bears(1, 2).is_weakened());
        assert_eq!(plain.mana_cost(), &[]);
        assert_eq!(plain.cost_now(), &[]);
        assert_eq!(plain.keywords, Vec::<String>::new());
        assert_eq!(plain.counters[0].label, "+1/+1");

        let hidden = CardView {
            name: None,
            type_line: None,
            current_type_line: None,
            ..bears(2, 2)
        };
        assert!(!hidden.is_creature());
        assert_eq!(hidden.name(), "");
        assert_eq!(hidden.type_line(), "");
        assert_eq!(hidden.current_type_line(), "");
    }
}
