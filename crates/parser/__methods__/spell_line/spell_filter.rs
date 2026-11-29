use vocabulary::effects;
use vocabulary::rules;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;
use winnow::token::literal;

pub fn spell_filter(input: &mut &str) -> ModalResult<effects::Filter> {
    alt((
        literal("nonblack creature").map(|_| effects::nonblack_creature()),
        literal("noncreature spell").map(|_| effects::noncreature_spell()),
        literal("creature spell").map(|_| effects::creature_spell()),
        literal("instant spell").map(|_| effects::instant_spell()),
        literal("any target").map(|_| effects::any_target()),
        literal("enchantment").map(|_| effects::enchantment()),
        literal("creature").map(|_| effects::creature()),
        literal("spell").map(|_| effects::spell()),
        literal("player").map(|_| effects::Filter::from(rules::PLAYER)),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use vocabulary::effects;
    use vocabulary::rules;

    use super::spell_filter;

    #[test]
    fn test_usage() {
        let mut input = "player";
        let parsed = spell_filter(&mut input).expect("player filters");
        assert_eq!(parsed, effects::Filter::from(rules::PLAYER));
    }
}
