use crate::cards;
use crate::turns;
use crate::zones;

pub struct Symbols;

impl Symbols {
    #[must_use]
    pub const fn card_type(card: cards::CardType) -> &'static str {
        match card {
            cards::CardType::Creature => "Creature",
            cards::CardType::Instant => "Instant",
            cards::CardType::Sorcery => "Sorcery",
            cards::CardType::Land => "Land",
            cards::CardType::Artifact => "Artifact",
            cards::CardType::Enchantment => "Enchantment",
            cards::CardType::Planeswalker => "Planeswalker",
        }
    }

    #[must_use]
    pub const fn zone(zone: zones::Zone) -> &'static str {
        match zone {
            zones::Zone::Library => "Library",
            zones::Zone::Hand => "Hand",
            zones::Zone::Battlefield => "Battlefield",
            zones::Zone::Graveyard => "Graveyard",
            zones::Zone::Exile => "Exile",
            zones::Zone::Stack => "Stack",
        }
    }

    #[must_use]
    pub const fn step(step: turns::Step) -> &'static str {
        match step {
            turns::Step::Untap => "Untap",
            turns::Step::Upkeep => "Upkeep",
            turns::Step::Draw => "Draw",
            turns::Step::PrecombatMain => "PrecombatMain",
            turns::Step::BeginningOfCombat => "BeginningOfCombat",
            turns::Step::DeclareAttackers => "DeclareAttackers",
            turns::Step::DeclareBlockers => "DeclareBlockers",
            turns::Step::CombatDamage => "CombatDamage",
            turns::Step::SecondCombatDamage => "SecondCombatDamage",
            turns::Step::EndOfCombat => "EndOfCombat",
            turns::Step::PostcombatMain => "PostcombatMain",
            turns::Step::End => "End",
            turns::Step::Cleanup => "Cleanup",
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::turns;
    use crate::zones;

    use super::Symbols;

    #[test]
    fn test_usage() {
        assert_eq!(Symbols::card_type(cards::CardType::Land), "Land");
        assert_eq!(Symbols::card_type(cards::CardType::Instant), "Instant");
        assert_eq!(Symbols::zone(zones::Zone::Hand), "Hand");
        assert_eq!(Symbols::step(turns::Step::PrecombatMain), "PrecombatMain");
        assert_eq!(Symbols::step(turns::Step::PostcombatMain), "PostcombatMain");
    }
}
