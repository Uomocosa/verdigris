use magic_vocabulary::PLAYER;
use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;
use winnow::token::literal;

pub fn spell_filter(input: &mut &str) -> ModalResult<logic::Filter> {
    alt((
        literal("nonblack creature").map(|_| card_text::creature() & !card_text::black()),
        literal("noncreature spell").map(|_| card_text::spell() & !magic_vocabulary::CREATURE),
        literal("creature spell").map(|_| card_text::spell() & magic_vocabulary::CREATURE),
        literal("instant spell").map(|_| card_text::spell() & magic_vocabulary::INSTANT),
        literal("any target").map(|_| card_text::any_target()),
        literal("enchantment").map(|_| card_text::enchantment()),
        literal("creature").map(|_| card_text::creature()),
        literal("spell").map(|_| card_text::spell()),
        literal("player").map(|_| logic::Filter::from(PLAYER)),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::PLAYER;

    use magic_vocabulary::logic;

    use super::spell_filter;

    #[test]
    fn test_usage() {
        let mut input = "player";
        let parsed = spell_filter(&mut input).expect("player filters");
        assert_eq!(parsed, logic::Filter::from(PLAYER));
    }
}
