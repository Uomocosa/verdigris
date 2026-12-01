use vocabulary::card_text;
use vocabulary::terms;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

pub fn opening_hand_rest(input: &mut &str) -> ModalResult<terms::Ability> {
    literal(
        "this card is in your opening hand, you may begin the game with it on the battlefield.",
    )
    .parse_next(input)?;
    Ok(terms::Ability::from(
        card_text::begin_the_game_with_it_on_the_battlefield(),
    ))
}

#[cfg(test)]
mod tests {
    use vocabulary::card_text;
    use vocabulary::terms;

    use super::opening_hand_rest;

    #[test]
    fn test_usage() {
        let mut input =
            "this card is in your opening hand, you may begin the game with it on the battlefield.";
        let parsed = opening_hand_rest(&mut input).expect("leyline opening hand parses");
        assert_eq!(
            parsed,
            terms::Ability::from(card_text::begin_the_game_with_it_on_the_battlefield())
        );
    }
}
