use vocabulary::card_text;
use vocabulary::logic;
use vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::{alt, cut_err};
use winnow::token::literal;

pub fn mana_rest(input: &mut &str) -> ModalResult<terms::Ability> {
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
    Ok(terms::Ability::from(card_text::tap_add(produces)))
}

#[cfg(test)]
mod tests {
    use vocabulary::logic;

    use vocabulary::card_text;
    use vocabulary::terms;

    use super::mana_rest;

    #[test]
    fn test_usage() {
        let mut input = "Add {C}.";
        let parsed = mana_rest(&mut input).expect("reliquary tower mana parses");
        assert_eq!(
            parsed,
            terms::Ability::from(card_text::tap_add(logic::ManaType::Colorless))
        );
    }
}
