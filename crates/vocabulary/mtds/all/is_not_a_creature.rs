use crate::CREATURE;
use crate::terms;

pub fn is_not_a_creature(all: &terms::All) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Characteristic(terms::Layered::LoseTypes(vec![CREATURE])),
    )
}

#[cfg(test)]
mod tests {
    use crate::CREATURE;
    use crate::card_text;
    use crate::creature;
    use crate::terms;

    use super::is_not_a_creature;

    #[test]
    fn test_usage() {
        let ability = is_not_a_creature(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Characteristic(terms::Layered::LoseTypes(vec![CREATURE])),
            "702.176a: it's not a creature"
        );
    }
}
