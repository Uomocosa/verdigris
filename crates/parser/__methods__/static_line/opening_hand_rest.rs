use vocabulary::abilities;
use winnow::ModalResult;
use winnow::Parser;
use winnow::token::literal;

pub fn opening_hand_rest(input: &mut &str) -> ModalResult<abilities::Ability> {
    literal(
        "this card is in your opening hand, you may begin the game with it on the battlefield.",
    )
    .parse_next(input)?;
    Ok(abilities::Ability::from(
        abilities::begin_the_game_with_it_on_the_battlefield(),
    ))
}

#[cfg(test)]
mod tests {
    use vocabulary::abilities;

    use super::opening_hand_rest;

    #[test]
    fn test_usage() {
        let mut input =
            "this card is in your opening hand, you may begin the game with it on the battlefield.";
        let parsed = opening_hand_rest(&mut input).expect("leyline opening hand parses");
        assert_eq!(
            parsed,
            abilities::Ability::from(abilities::begin_the_game_with_it_on_the_battlefield())
        );
    }
}
