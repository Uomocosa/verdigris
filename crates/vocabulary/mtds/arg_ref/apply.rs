use crate::logic;
use crate::terms;

pub fn apply(who: terms::ArgRef, modification: terms::Modification) -> logic::Lasting {
    logic::Lasting::from(
        logic::Effect::from_kind(terms::EffectKind::ApplyModification(modification))
            .object_from(who),
    )
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::apply;

    #[test]
    fn test_usage() {
        let who = terms::ArgRef::Created;
        let modification = terms::Modification::Characteristic(terms::Layered::ModifyPT {
            power: 1,
            toughness: 1,
        });
        let lasting = apply(who, modification.clone());
        assert_eq!(
            lasting.kind,
            terms::EffectKind::ApplyModification(modification)
        );
        assert_eq!(lasting.object, Some(who));
    }
}
