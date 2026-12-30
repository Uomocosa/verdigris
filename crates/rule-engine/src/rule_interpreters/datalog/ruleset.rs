use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Component;
use bevy::prelude::Entity;
use std::collections::BTreeMap;

use crate::datalog;
use crate::events;
use magic_vocabulary::logic::event::Event;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct Ruleset {
    pub(crate) base: BTreeMap<&'static str, Vec<frogmyr::Rule>>,
    pub(crate) cards: BTreeMap<u64, Vec<datalog::CompiledCardRules>>,
    pub(crate) revision: u64,
}

impl Default for Ruleset {
    fn default() -> Self {
        let mut base = BTreeMap::new();
        base.insert(
            *events::Activate::ID,
            Self::base_rules::<events::Activate>(),
        );
        base.insert(*events::Play::ID, Self::base_rules::<events::Play>());
        base.insert(*events::Cast::ID, Self::base_rules::<events::Cast>());
        base.insert(*events::Attack::ID, Self::base_rules::<events::Attack>());
        base.insert(
            *events::DeclareBlocker::ID,
            Self::base_rules::<events::DeclareBlocker>(),
        );
        base.insert(
            *events::BecomeTarget::ID,
            Self::base_rules::<events::BecomeTarget>(),
        );
        base.insert(*events::Discard::ID, Self::base_rules::<events::Discard>());
        base.insert(
            *events::MoveToZone::ID,
            Self::base_rules::<events::MoveToZone>(),
        );
        Self {
            base,
            cards: BTreeMap::new(),
            revision: 0,
        }
    }
}

#[atomic_delegates]
impl Ruleset {
    #[must_use]
    pub fn program_for(&self, event: &'static str) -> frogmyr::Program {}
    pub fn compile_source(
        &mut self,
        source: bevy::prelude::Entity,
        compiled: datalog::CompiledCardRules,
    ) {
    }
}

#[atomic_delegates]
impl Ruleset {
    #[must_use]
    pub(crate) fn base_rules<E: datalog::traits::datalog_event::DatalogEvent>() -> Vec<frogmyr::Rule>
    {
    }
    #[must_use]
    pub(crate) fn considered_rules() -> Vec<frogmyr::Rule> {}
    #[must_use]
    pub(crate) fn program_for_all(&self) -> frogmyr::Program {}
    #[must_use]
    pub(crate) fn remap_fragment_rules(
        rules: &[frogmyr::Rule],
        offset: usize,
    ) -> Vec<frogmyr::Rule> {
    }
}

impl Ruleset {
    pub(crate) fn remove_source(&mut self, source: Entity) {
        if self.cards.remove(&source.to_bits()).is_some() {
            self.revision = self.revision.wrapping_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::datalog::Ruleset;
    use crate::events;
    use magic_vocabulary::logic::event::Event;

    #[test]
    fn test_usage() {
        let ruleset = Ruleset::default();
        assert_eq!(ruleset.revision, 0);
        assert_eq!(
            ruleset.cards,
            std::collections::BTreeMap::<u64, Vec<datalog::CompiledCardRules>>::new()
        );
        for event in [
            *events::Activate::ID,
            *events::Play::ID,
            *events::Cast::ID,
            *events::Attack::ID,
            *events::DeclareBlocker::ID,
            *events::BecomeTarget::ID,
            *events::Discard::ID,
        ] {
            assert!(ruleset.base.contains_key(event));
            assert_ne!(
                ruleset.program_for(event).rules,
                Vec::<frogmyr::Rule>::new()
            );
        }
        assert_eq!(
            ruleset.program_for("no/such-event").rules,
            Vec::<frogmyr::Rule>::new()
        );
        let play = ruleset.program_for(*events::Play::ID);
        assert!(play.rules.iter().any(|rule| *rule.head.rel == "candidate"));
        assert!(play.rules.iter().any(|rule| *rule.head.rel == "violates"));
        let mut stored = Ruleset::default();
        let compiled = datalog::CompiledCardRules {
            event: *events::Play::ID,
            rules: datalog::Solver::candidate_for::<events::Play>(),
            holds_used: 0,
            inputs: Vec::new(),
        };
        stored.compile_source(bevy::prelude::Entity::PLACEHOLDER, compiled);
        assert_eq!(stored.revision, 1);
        stored.remove_source(bevy::prelude::Entity::PLACEHOLDER);
        assert_eq!(stored.revision, 2);
        assert_eq!(
            stored.cards,
            std::collections::BTreeMap::<u64, Vec<datalog::CompiledCardRules>>::new()
        );
        stored.remove_source(bevy::prelude::Entity::PLACEHOLDER);
        assert_eq!(stored.revision, 2);
    }
}
