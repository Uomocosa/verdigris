use crate::logic;

pub fn instead_if(
    mut effect: logic::Effect,
    when: impl Into<logic::Condition>,
    instead: impl Into<logic::Effect>,
) -> logic::Effect {
    fn append(existing: Option<logic::Condition>, condition: logic::Condition) -> logic::Condition {
        match existing {
            Some(existing) => existing & condition,
            None => condition,
        }
    }
    let when = when.into();
    let continuation = effect.then.take();
    let mut default = effect.if_(!when.clone());
    if let Some(target) = &mut default.target {
        target.when = Some(append(target.when.take(), !when.clone()));
    }
    let mut branch = instead.into().if_(when.clone());
    if let Some(target) = &mut branch.target {
        target.when = Some(append(target.when.take(), when));
    }
    let branch = match continuation {
        Some(rest) => branch.append_last(*rest),
        None => branch,
    };
    default.then = Some(Box::new(branch));
    default
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::instead_if;

    #[test]
    fn test_usage() {
        let creature = card_text::target(1, card_text::creature());
        let nonland = card_text::target(1, card_text::permanent());
        let effect = instead_if(
            card_text::destroy(creature.clone()),
            logic::Condition::True,
            card_text::destroy(nonland.clone()),
        );
        assert_eq!(
            effect.target,
            Some(creature.only_if(!logic::Condition::True)),
            "601.2c: the default branch's target is required only while the condition does not hold"
        );
        let branch = effect.then.as_deref().expect("the instead branch is chained");
        assert_eq!(
            branch.target,
            Some(nonland.only_if(logic::Condition::True)),
            "601.2c: the instead branch's target is required only while the condition holds"
        );
        assert!(matches!(effect.kind, terms::EffectKind::Conditional { .. }));
        assert!(matches!(branch.kind, terms::EffectKind::Conditional { .. }));
        let continued = instead_if(
            card_text::draw(1).then(|_| card_text::gain_life(1)),
            logic::Condition::True,
            card_text::draw(2),
        );
        let after = continued
            .then
            .as_deref()
            .and_then(|branch| branch.then.as_deref())
            .expect("the instruction written after the branch still follows it");
        assert_eq!(
            after.kind,
            terms::EffectKind::GainLife(terms::Amount::Fixed(1)),
            "an instruction after the effect runs in either branch, unwrapped"
        );
    }
}
