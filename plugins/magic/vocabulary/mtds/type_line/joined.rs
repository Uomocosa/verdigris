use crate::logic;

pub fn joined(mut line: logic::TypeLine, other: logic::TypeLine) -> logic::TypeLine {
    for supertype in other.supertypes {
        if !line.supertypes.contains(&supertype) {
            line.supertypes.push(supertype);
        }
    }
    for card_type in other.types {
        if !line.types.contains(&card_type) {
            line.types.push(card_type);
        }
    }
    for subtype in other.subtypes {
        if !line.subtypes.contains(&subtype) {
            line.subtypes.push(subtype);
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use crate::CREATURE;
    use crate::ELEMENTAL;
    use crate::logic;
    use crate::terms;

    use super::joined;

    #[test]
    fn test_usage() {
        let line = joined(
            logic::TypeLine::from(terms::Supertype::Legendary),
            logic::TypeLine::from(CREATURE),
        );
        assert_eq!(line.supertypes, vec![terms::Supertype::Legendary]);
        assert_eq!(line.types, vec![CREATURE]);
        let line = joined(line, logic::TypeLine::from(ELEMENTAL));
        assert_eq!(line.subtypes, vec![ELEMENTAL]);
        let line = joined(line, logic::TypeLine::from(CREATURE));
        assert_eq!(line.types, vec![CREATURE], "a type named twice stays once");
    }
}
