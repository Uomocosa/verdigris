use verdigris_rule_engine::cards::CardDefinition;

use crate::MagicMatch;
use verdigris_rule_engine::effects::EffectKind;
use verdigris_rule_engine::prelude::Amount;

pub fn mode_text(definition: &CardDefinition, source_name: &str, mode: usize) -> Option<String> {
    let effect = definition.spell_ability()?.modes()?.modes.get(mode)?;
    let EffectKind::Damage(amount) = &effect.kind else {
        return None;
    };
    let Amount::Fixed(amount) = amount else {
        return None;
    };
    match &effect.target {
        Some(target) => {
            let words = MagicMatch::mode_filter_words(&target.filter)?;
            Some(format!(
                "{source_name} deals {amount} damage to target {words}"
            ))
        }
        None => Some(format!("{source_name} deals {amount} damage")),
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::BARBED_LIGHTNING;

    use super::mode_text;

    #[test]
    fn test_usage() {
        let definition = (BARBED_LIGHTNING.definition)();
        assert_eq!(
            mode_text(&definition, "Barbed Lightning", 0).as_deref(),
            Some("Barbed Lightning deals 3 damage to target creature")
        );
        assert_eq!(
            mode_text(&definition, "Barbed Lightning", 1).as_deref(),
            Some("Barbed Lightning deals 3 damage to target player or planeswalker")
        );
        assert_eq!(mode_text(&definition, "Barbed Lightning", 2), None);
    }
}
