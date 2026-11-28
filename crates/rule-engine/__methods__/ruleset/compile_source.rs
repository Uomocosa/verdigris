use bevy::prelude::Entity;

use crate::legality;

pub fn compile_source(
    ruleset: &mut legality::Ruleset,
    source: Entity,
    compiled: legality::CompiledCardRules,
) {
    if compiled.rules.is_empty() {
        if let Some(fragments) = ruleset.cards.get_mut(&source.to_bits()) {
            let before = fragments.len();
            fragments.retain(|known| known.event != compiled.event);
            if fragments.len() != before {
                if fragments.is_empty() {
                    ruleset.cards.remove(&source.to_bits());
                }
                ruleset.revision = ruleset.revision.wrapping_add(1);
            }
        }
        return;
    }
    let fragments = ruleset.cards.entry(source.to_bits()).or_default();
    if let Some(found) = fragments.iter_mut().find(|known| known.event == compiled.event) {
        if found.inputs == compiled.inputs {
            return;
        }
        *found = compiled;
    } else {
        fragments.push(compiled);
    }
    ruleset.revision = ruleset.revision.wrapping_add(1);
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality;
    use vocabulary::rules::traits::event::Event;

    use super::compile_source;

    #[test]
    fn test_usage() {
        let mut ruleset = legality::Ruleset::default();
        assert_eq!(ruleset.revision, 0);
        let compiled = legality::CompiledCardRules {
            event: *events::Play::ID,
            rules: Vec::new(),
            holds_used: 0,
            inputs: Vec::new(),
        };
        compile_source(&mut ruleset, bevy::prelude::Entity::PLACEHOLDER, compiled);
        assert_eq!(ruleset.revision, 0);
        assert_eq!(
            ruleset.cards,
            std::collections::BTreeMap::<u64, Vec<legality::CompiledCardRules>>::new()
        );
    }
}
