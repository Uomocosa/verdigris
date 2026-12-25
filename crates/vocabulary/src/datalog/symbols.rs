use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

pub struct Symbols;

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

#[atomic_delegates]
impl Symbols {
    #[must_use]
    pub fn interned_name(name: &str) -> &'static str {}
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
}
