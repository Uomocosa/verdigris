use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::AtomicUsize;
use std::sync::{Mutex, OnceLock};

pub struct Symbols;

pub(crate) static INTERNED_NAMES: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();

pub(crate) static DESERIALIZED_NEW_NAMES: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    pub(crate) static ACTIVE_NAME_BUDGET: RefCell<Option<usize>> = const { RefCell::new(None) };
}

impl Symbols {
    #[must_use]
    pub const fn card_type(card: terms::CardType) -> &'static str {
        match card {
            terms::CardType::Creature => "Creature",
            terms::CardType::Instant => "Instant",
            terms::CardType::Sorcery => "Sorcery",
            terms::CardType::Land => "Land",
            terms::CardType::Artifact => "Artifact",
            terms::CardType::Enchantment => "Enchantment",
            terms::CardType::Planeswalker => "Planeswalker",
            terms::CardType::Conspiracy => "Conspiracy",
            terms::CardType::Kindred => "Kindred",
        }
    }

    #[must_use]
    pub const fn color(color: terms::Color) -> &'static str {
        match color {
            terms::Color::White => "White",
            terms::Color::Blue => "Blue",
            terms::Color::Black => "Black",
            terms::Color::Red => "Red",
            terms::Color::Green => "Green",
        }
    }

    #[must_use]
    pub const fn supertype(supertype: terms::Supertype) -> &'static str {
        match supertype {
            terms::Supertype::Basic => "Basic",
            terms::Supertype::Legendary => "Legendary",
            terms::Supertype::Ongoing => "Ongoing",
            terms::Supertype::Snow => "Snow",
            terms::Supertype::World => "World",
        }
    }

    #[must_use]
    pub const fn zone(zone: terms::ZoneName) -> &'static str {
        match zone {
            terms::ZoneName::Library => "Library",
            terms::ZoneName::Hand => "Hand",
            terms::ZoneName::Battlefield => "Battlefield",
            terms::ZoneName::Graveyard => "Graveyard",
            terms::ZoneName::Exile => "Exile",
            terms::ZoneName::Stack => "Stack",
            terms::ZoneName::Command => "Command",
        }
    }

    #[must_use]
    pub const fn step(step: logic::Step) -> &'static str {
        match step {
            logic::Step::Untap => "Untap",
            logic::Step::Upkeep => "Upkeep",
            logic::Step::Draw => "Draw",
            logic::Step::PrecombatMain => "PrecombatMain",
            logic::Step::BeginningOfCombat => "BeginningOfCombat",
            logic::Step::DeclareAttackers => "DeclareAttackers",
            logic::Step::DeclareBlockers => "DeclareBlockers",
            logic::Step::CombatDamage => "CombatDamage",
            logic::Step::SecondCombatDamage => "SecondCombatDamage",
            logic::Step::EndOfCombat => "EndOfCombat",
            logic::Step::PostcombatMain => "PostcombatMain",
            logic::Step::End => "End",
            logic::Step::Cleanup => "Cleanup",
        }
    }
}

#[rustfmt::skip]
impl Symbols {
    #[must_use] pub(crate) fn interned_names() -> &'static Mutex<HashMap<String, &'static str>> { INTERNED_NAMES.get_or_init(|| Mutex::new(HashMap::new())) }
}

#[atomic_delegates]
impl Symbols {
    #[must_use]
    pub fn interned_name(name: &str) -> &'static str {}

    pub fn deserialize_name(name: String) -> Result<&'static str, String> {}

    pub fn with_name_budget<T>(new_names_left: usize, work: impl FnOnce() -> T) -> (T, usize) {}
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::Symbols;

    #[test]
    fn test_usage() {
        assert_eq!(Symbols::card_type(terms::CardType::Land), "Land");
        assert_eq!(Symbols::card_type(terms::CardType::Instant), "Instant");
        assert_eq!(Symbols::color(terms::Color::Black), "Black");
        assert_eq!(Symbols::supertype(terms::Supertype::Basic), "Basic");
        assert_eq!(Symbols::zone(terms::ZoneName::Hand), "Hand");
        assert_eq!(Symbols::interned_name("Lore Weaver"), "Lore Weaver");
        assert!(std::ptr::eq(
            Symbols::interned_name("Lore Weaver"),
            Symbols::interned_name("Lore Weaver")
        ));
        assert_eq!(Symbols::step(logic::Step::PrecombatMain), "PrecombatMain");
        assert_eq!(Symbols::step(logic::Step::PostcombatMain), "PostcombatMain");
    }
    #[test]
    fn name_budget_refuses_new_names_after_it_is_spent() {
        let known = Symbols::deserialize_name(String::from("cardbytes-budget-test/known")).unwrap();
        let (results, left) = Symbols::with_name_budget(2, || {
            [
                Symbols::deserialize_name(String::from("cardbytes-budget-test/known")),
                Symbols::deserialize_name(String::from("cardbytes-budget-test/one")),
                Symbols::deserialize_name(String::from("cardbytes-budget-test/two")),
                Symbols::deserialize_name(String::from("cardbytes-budget-test/three")),
                Symbols::deserialize_name("x".repeat(129)),
            ]
        });
        assert_eq!(results[0], Ok(known), "a name already known is free");
        assert!(results[1].is_ok() && results[2].is_ok());
        assert!(results[3].is_err(), "the third new name is over the budget");
        assert!(results[4].is_err(), "a new name over 128 bytes is refused");
        assert_eq!(left, 0);
        assert!(
            Symbols::deserialize_name(String::from("cardbytes-budget-test/three")).is_ok(),
            "outside the budget there is no per-call budget, only the host's whole-life cap"
        );
    }
}
