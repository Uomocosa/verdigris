use vocabulary::card_text;
use vocabulary::logic;
use vocabulary::rules;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;
use winnow::token::literal;

pub fn spell_filter(input: &mut &str) -> ModalResult<logic::Filter> {
    alt((
        literal("nonblack creature").map(|_| card_text::nonblack_creature()),
        literal("noncreature spell").map(|_| card_text::noncreature_spell()),
        literal("creature spell").map(|_| card_text::creature_spell()),
        literal("instant spell").map(|_| card_text::instant_spell()),
        literal("any target").map(|_| card_text::any_target()),
        literal("enchantment").map(|_| card_text::enchantment()),
        literal("creature").map(|_| card_text::creature()),
        literal("spell").map(|_| card_text::spell()),
        literal("player").map(|_| logic::Filter::from(rules::PLAYER)),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use vocabulary::logic;

    use vocabulary::rules;

    use super::spell_filter;

    #[test]
    fn test_usage() {
        let mut input = "player";
        let parsed = spell_filter(&mut input).expect("player filters");
        assert_eq!(parsed, logic::Filter::from(rules::PLAYER));
    }
}
