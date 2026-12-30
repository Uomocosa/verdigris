use crate::logic;
use crate::terms;

pub fn do_(group: &logic::ObjectsGroup, effect: logic::Effect) -> logic::Effect {
    let filter: &logic::Filter = group;
    let base =
        terms::fused_target_requirements(&effect).iter().map(|requirement| requirement.count).sum();
    let mut targets = Vec::new();
    let condition: logic::Condition = (*filter).clone().into();
    let condition = logic::ObjectsGroup::hoist_target(condition, base, &mut targets);
    let mut effect = logic::Effect {
        kind: terms::EffectKind::Each(
            logic::Filter::from_condition(condition),
            Box::new(effect.kind.clone()),
        ),
        ..effect
    };
    if effect.target.is_none() {
        effect.target = targets.into_iter().next();
    }
    effect
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::do_;

    #[test]
    fn test_usage() {
        let filter = card_text::land() & card_text::controlled_by(card_text::target(1, PLAYER));
        let effect = do_(&logic::ObjectsGroup(filter), card_text::draw(1));
        assert_eq!(effect.target, Some(card_text::target(1, PLAYER)));
        assert!(matches!(effect.kind, terms::EffectKind::Each(_, _)));
    }
}
