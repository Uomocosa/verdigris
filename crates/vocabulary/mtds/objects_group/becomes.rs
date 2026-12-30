use crate::logic;
use crate::terms;

pub fn becomes(all: &logic::ObjectsGroup, line: impl Into<logic::TypeLine>) -> terms::Continuous {
    let line: logic::TypeLine = line.into();
    let retention = line.becomes_retention();
    terms::Continuous::new(
        all,
        terms::Modification::Characteristic(terms::Layered::BecomeTypes {
            supertypes: line.supertypes,
            types: line.types,
            subtypes: line.subtypes,
            retention,
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::CREATURE;
    use crate::ELEMENTAL;
    use crate::card_text;
    use crate::creature;
    use crate::terms;

    use super::becomes;

    #[test]
    fn test_usage() {
        let ability = becomes(
            &card_text::all(creature()),
            terms::Supertype::Legendary & ELEMENTAL & CREATURE,
        );
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Characteristic(terms::Layered::BecomeTypes {
                supertypes: vec![terms::Supertype::Legendary],
                types: vec![CREATURE],
                subtypes: vec![ELEMENTAL],
                retention: terms::BecomeTypesRetention::ReplaceCreatureSubtypes,
            }),
            "205.1b: a creature type named replaces existing creature types, supertypes ride along"
        );
        let single = becomes(&card_text::all(creature()), CREATURE);
        assert_eq!(
            single.modification,
            terms::Modification::Characteristic(terms::Layered::BecomeTypes {
                supertypes: Vec::new(),
                types: vec![CREATURE],
                subtypes: Vec::new(),
                retention: terms::BecomeTypesRetention::RetainAll,
            }),
            "a single card type works alone and keeps prior types (205.1b)"
        );
    }
}
