use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::{alt, cut_err};
use winnow::token::literal;

use crate::grammar;

pub fn draw_phrase(input: &mut &str) -> ModalResult<logic::Effect> {
    literal("draw ").parse_next(input)?;
    let count = cut_err(alt((
        literal("a card.").map(|_| 1_u32),
        (grammar::spell_line::SpellLine::number, literal(" cards.")).map(|(count, _)| count),
    )))
    .parse_next(input)?;
    Ok(card_text::draw(count))
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;

    use super::draw_phrase;

    #[test]
    fn test_usage() {
        let mut input = "draw a card.";
        let parsed = draw_phrase(&mut input).expect("singular draw parses");
        assert_eq!(parsed, card_text::draw(1));
        let mut input = "draw two cards.";
        let parsed = draw_phrase(&mut input).expect("plural draw parses");
        assert_eq!(parsed, card_text::draw(2));
    }
}
