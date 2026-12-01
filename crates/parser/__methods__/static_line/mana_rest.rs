use vocabulary::card_text;
use vocabulary::cards;
use vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::{alt, cut_err};
use winnow::token::literal;

pub fn mana_rest(input: &mut &str) -> ModalResult<terms::Ability> {
    literal("Add ").parse_next(input)?;
    let produces = cut_err(alt((
        literal("{W}").map(|_| cards::ManaType::Color(cards::Color::White)),
        literal("{U}").map(|_| cards::ManaType::Color(cards::Color::Blue)),
        literal("{B}").map(|_| cards::ManaType::Color(cards::Color::Black)),
        literal("{R}").map(|_| cards::ManaType::Color(cards::Color::Red)),
        literal("{G}").map(|_| cards::ManaType::Color(cards::Color::Green)),
        literal("{C}").map(|_| cards::ManaType::Colorless),
    )))
    .parse_next(input)?;
    cut_err(literal(".")).parse_next(input)?;
    Ok(terms::Ability::from(card_text::tap_add(produces)))
}

#[cfg(test)]
mod tests {
    use vocabulary::card_text;
    use vocabulary::terms;

    use vocabulary::cards;

    use super::mana_rest;

    #[test]
    fn test_usage() {
        let mut input = "Add {C}.";
        let parsed = mana_rest(&mut input).expect("reliquary tower mana parses");
        assert_eq!(
            parsed,
            terms::Ability::from(card_text::tap_add(cards::ManaType::Colorless))
        );
    }
}
