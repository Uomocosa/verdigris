use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use magic_vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::{alt, cut_err};
use winnow::token::literal;

pub fn mana_rest(input: &mut &str) -> ModalResult<logic::Ability> {
    literal("Add ").parse_next(input)?;
    let produces = cut_err(alt((
        literal("{W}").map(|_| logic::ManaType::Color(terms::Color::White)),
        literal("{U}").map(|_| logic::ManaType::Color(terms::Color::Blue)),
        literal("{B}").map(|_| logic::ManaType::Color(terms::Color::Black)),
        literal("{R}").map(|_| logic::ManaType::Color(terms::Color::Red)),
        literal("{G}").map(|_| logic::ManaType::Color(terms::Color::Green)),
        literal("{C}").map(|_| logic::ManaType::Colorless),
    )))
    .parse_next(input)?;
    cut_err(literal(".")).parse_next(input)?;
    Ok(logic::Ability::from(card_text::tap_add(produces)))
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic;

    use magic_vocabulary::card_text;

    use super::mana_rest;

    #[test]
    fn test_usage() {
        let mut input = "Add {C}.";
        let parsed = mana_rest(&mut input).expect("reliquary tower mana parses");
        assert_eq!(
            parsed,
            logic::Ability::from(card_text::tap_add(logic::ManaType::Colorless))
        );
    }
}
