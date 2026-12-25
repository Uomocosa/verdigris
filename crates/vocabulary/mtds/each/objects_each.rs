use crate::logic;
use crate::terms;

pub fn objects_each(filter: &logic::Filter, effect: logic::Effect) -> logic::Effect {
    let base =
        terms::fused_target_requirements(&effect).iter().map(|requirement| requirement.count).sum();
    let mut targets = Vec::new();
    let condition = logic::Each::hoist_target((**filter).clone(), base, &mut targets);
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
    use crate::card_text;
    use crate::terms;

    use super::objects_each;

    #[test]
    fn test_usage() {
        let filter =
            card_text::land() & card_text::controlled_by(card_text::target(1, card_text::player()));
        let effect = objects_each(&filter, card_text::draw(1));
        assert_eq!(
            effect.target,
            Some(card_text::target(1, card_text::player()))
        );
        assert!(matches!(effect.kind, terms::EffectKind::Each(_, _)));
    }
}
