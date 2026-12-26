use crate::card_text;
use crate::logic;
use crate::terms;

pub fn linked_to(
    effect: logic::Effect,
    target: impl Into<logic::Target>,
    designation: terms::Designation,
) -> logic::Effect {
    effect.to(target).then(|created| card_text::linked(created, terms::ArgRef::Chosen, designation))
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;
    use crate::creature;
    use crate::keywords::haunt::HAUNTING;
    use crate::terms;

    use super::linked_to;

    #[test]
    fn test_usage() {
        let target = card_text::target(1, creature());
        let effect = linked_to(card_text::exile(THIS).into(), target.clone(), HAUNTING);
        assert_eq!(effect.target, Some(target));
        assert_eq!(effect.kind, terms::EffectKind::Exile);
        assert!(effect.then.is_some());
    }
}
