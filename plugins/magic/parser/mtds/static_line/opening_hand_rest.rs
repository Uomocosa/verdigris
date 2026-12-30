use magic_vocabulary::card_text;
use magic_vocabulary::logic;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

pub fn opening_hand_rest(input: &mut &str) -> ModalResult<logic::Ability> {
    literal(
        "this card is in your opening hand, you may begin the game with it on the battlefield.",
    )
    .parse_next(input)?;
    Ok(logic::Ability::from(
        card_text::begin_the_game_with_it_on_the_battlefield(),
    ))
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text;
    use magic_vocabulary::logic;

    use super::opening_hand_rest;

    #[test]
    fn test_usage() {
        let mut input =
            "this card is in your opening hand, you may begin the game with it on the battlefield.";
        let parsed = opening_hand_rest(&mut input).expect("leyline opening hand parses");
        assert_eq!(
            parsed,
            logic::Ability::from(card_text::begin_the_game_with_it_on_the_battlefield())
        );
    }
}
