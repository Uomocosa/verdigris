use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use magic_vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::{alt, cut_err, opt};
use winnow::token::literal;

use crate::grammar;

pub fn targeted_rest(input: &mut &str) -> ModalResult<logic::Effect> {
    literal(" ").parse_next(input)?;
    let filter = grammar::spell_line::SpellLine::spell_filter.parse_next(input)?;
    let verb = alt((" discards ", " mills ", " draws ", " gets ")).parse_next(input)?;
    match verb {
        " discards " => {
            let count = grammar::spell_line::SpellLine::number.parse_next(input)?;
            literal(" cards.").parse_next(input)?;
            Ok(card_text::target(1, filter).discard(count))
        }
        " mills " => {
            let count = grammar::spell_line::SpellLine::number.parse_next(input)?;
            literal(" cards.").parse_next(input)?;
            Ok(card_text::target(1, filter).mill(count))
        }
        " draws " => {
            let drawn = grammar::spell_line::SpellLine::number.parse_next(input)?;
            literal(" cards").parse_next(input)?;
            let mut combined = card_text::draw(drawn);
            loop {
                if opt(literal(".")).parse_next(input)?.is_some() {
                    break;
                }
                alt((literal(", and "), literal(", "), literal(" and "))).parse_next(input)?;
                let item = cut_err(alt((
                    grammar::spell_line::SpellLine::loses_life_phrase,
                    grammar::spell_line::SpellLine::gets_counters_phrase,
                )))
                .parse_next(input)?;
                combined = combined & item;
            }
            Ok(card_text::target(1, filter).do_(combined))
        }
        _ => {
            let power = grammar::spell_line::SpellLine::signed.parse_next(input)?;
            literal("/").parse_next(input)?;
            let toughness = grammar::spell_line::SpellLine::signed.parse_next(input)?;
            literal(" until end of turn.").parse_next(input)?;
            Ok(card_text::target(1, filter)
                .get(terms::PowerToughness { power, toughness })
                .until_end_of_turn())
        }
    }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::PLAYER;

    use magic_vocabulary::terms;

    use magic_vocabulary::card_text;

    use super::targeted_rest;

    #[test]
    fn test_usage() {
        let mut input = " player draws two cards and loses 2 life.";
        let parsed = targeted_rest(&mut input).expect("targeted rest parses");
        assert_eq!(
            parsed,
            card_text::target(1, PLAYER).do_(card_text::draw(2) & card_text::lose_life(2))
        );
    }

    #[test]
    fn boost_until_end_of_turn_matches_its_reference_builder() {
        let mut input = " creature gets +3/+3 until end of turn.";
        let parsed = targeted_rest(&mut input).expect("boost parses");
        assert_eq!(
            parsed,
            card_text::target(1, card_text::creature())
                .get(terms::PowerToughness {
                    power: 3,
                    toughness: 3
                })
                .until_end_of_turn()
        );
    }

    #[test]
    fn comma_list_chains_draw_lose_life_and_poison_counters() {
        let mut input = " player draws three cards, loses 3 life, and gets three poison counters.";
        let parsed = targeted_rest(&mut input).expect("caress tail parses");
        assert_eq!(
            parsed,
            card_text::target(1, PLAYER).do_(
                card_text::draw(3)
                    & card_text::lose_life(3)
                    & card_text::get(magic_vocabulary::terms::CounterAmount {
                        count: 3.into(),
                        kind: magic_vocabulary::POISON,
                    })
            )
        );
    }
}
