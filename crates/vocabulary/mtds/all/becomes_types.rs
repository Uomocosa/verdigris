use crate::terms;

pub fn becomes_types(
    all: &terms::All,
    types: impl IntoIterator<Item = terms::CardType>,
    subtypes: impl IntoIterator<Item = terms::SubtypeId>,
    retention: terms::BecomeTypesRetention,
) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Characteristic(terms::Layered::BecomeTypes {
            types: types.into_iter().collect(),
            subtypes: subtypes.into_iter().collect(),
            retention,
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::CREATURE;
    use crate::card_text;
    use crate::creature;
    use crate::prelude::{ARTIFACT, ELEMENTAL};
    use crate::terms;

    use super::becomes_types;

    #[test]
    fn test_usage() {
        let ability = becomes_types(
            &card_text::all(creature()),
            [ARTIFACT, CREATURE],
            [ELEMENTAL],
            terms::BecomeTypesRetention::ReplaceCreatureSubtypes,
        );
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Characteristic(terms::Layered::BecomeTypes {
                types: vec![ARTIFACT, CREATURE],
                subtypes: vec![ELEMENTAL],
                retention: terms::BecomeTypesRetention::ReplaceCreatureSubtypes,
            })
        );
    }
}
