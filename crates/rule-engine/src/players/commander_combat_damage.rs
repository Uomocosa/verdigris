use std::collections::BTreeMap;

use bevy::prelude::Component;
use derive_more::Deref;

#[derive(Component, Debug, Clone, Default, PartialEq, Eq, Deref)]
pub struct CommanderCombatDamage {
    pub by_commander: BTreeMap<String, u32>,
}

impl CommanderCombatDamage {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

#[rustfmt::skip]
impl CommanderCombatDamage {
    #[must_use]
    pub fn damage_from(&self, commander: &str) -> u32 {
        self.by_commander.get(commander).copied().unwrap_or_default()
    }

    #[must_use]
    pub fn any_at_least(&self, threshold: u32) -> bool {
        self.by_commander.values().any(|total| *total >= threshold)
    }
}

impl CommanderCombatDamage {
    pub fn record(&mut self, commander: &str, amount: u32) {
        let total = self.by_commander.entry(commander.to_owned()).or_default();
        *total = total.saturating_add(amount);
    }
}

#[cfg(test)]
mod tests {
    use super::CommanderCombatDamage;

    #[test]
    fn test_usage() {
        let mut damage = CommanderCombatDamage::new();
        assert_eq!(damage.damage_from("Rust Goliath"), 0);
        damage.record("Rust Goliath", 10);
        damage.record("Rust Goliath", 10);
        damage.record("Other Commander", 3);
        assert_eq!(damage.damage_from("Rust Goliath"), 20);
        assert!(!damage.any_at_least(21));
        damage.record("Rust Goliath", 1);
        assert!(damage.any_at_least(21));
    }
}
