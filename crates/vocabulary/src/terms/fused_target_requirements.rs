use crate::logic;

/// A fused spell’s halves’ target requirements, in order.
///
/// # Notes
///
/// In order means: the spell effect’s own target, then each `then` follow-up’s, down
/// the chain the fused effect is built as (`terms::CastForm::Fused`’s considered
/// definition, 702.102d).
///
/// A half whose effect carries several targets in one requirement (`count` above 1) is
/// one entry here; casting asks it once and resolution consumes `count` chosen targets
/// for it. An “up to” requirement that chose fewer than `count` targets cannot be told
/// apart from the next half’s targets in the chosen list, so such a fused spell would
/// misassign them; no pool card has one (Wear // Tear: one each).
#[must_use]
pub fn fused_target_requirements(effect: &logic::Effect) -> Vec<logic::Target> {
    let mut requirements = Vec::new();
    let mut current = Some(effect);
    while let Some(current_effect) = current {
        if let Some(target) = &current_effect.target {
            requirements.push(target.clone());
        }
        current = current_effect.then.as_deref();
    }
    requirements
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::fused_target_requirements;

    #[test]
    fn test_usage() {
        let target = card_text::target(1, card_text::artifact());
        let effect = card_text::destroy(target.clone());
        assert_eq!(fused_target_requirements(&effect), vec![target.clone()]);
        let untargeted = card_text::gain_life(2);
        assert_eq!(
            fused_target_requirements(&untargeted),
            Vec::<logic::Target>::new()
        );
        let other = card_text::target(1, card_text::enchantment());
        let chained = logic::Effect {
            then: Some(Box::new(card_text::destroy(other.clone()))),
            ..effect
        };
        assert_eq!(
            fused_target_requirements(&chained),
            vec![target, other],
            "702.102d: the left half’s requirement, then the right half’s"
        );
        let _ = logic::Cost::default();
        let _ = terms::CastForm::Fused;
    }
}
