use verdigris_rule_engine::cards::{Color, ManaSymbol};

pub fn mana_symbol(token: &str) -> Option<ManaSymbol> {
    let parse_color = |code: &str| match code {
        "W" => Some(Color::White),
        "U" => Some(Color::Blue),
        "B" => Some(Color::Black),
        "R" => Some(Color::Red),
        "G" => Some(Color::Green),
        _ => None,
    };
    let parts: Vec<_> = token.split('/').collect();
    match parts.as_slice() {
        ["W"] => Some(ManaSymbol::White),
        ["U"] => Some(ManaSymbol::Blue),
        ["B"] => Some(ManaSymbol::Black),
        ["R"] => Some(ManaSymbol::Red),
        ["G"] => Some(ManaSymbol::Green),
        ["C"] => Some(ManaSymbol::Colorless),
        ["S"] => Some(ManaSymbol::Snow),
        ["2", color] => parse_color(color).map(ManaSymbol::TwoHybrid),
        ["C", color] => parse_color(color).map(ManaSymbol::ColorlessHybrid),
        [color, "P"] => parse_color(color).map(ManaSymbol::Phyrexian),
        [first, second, "P"] => parse_color(first)
            .zip(parse_color(second))
            .map(|(first, second)| ManaSymbol::PhyrexianHybrid(first, second)),
        [first, second] => parse_color(first)
            .zip(parse_color(second))
            .map(|(first, second)| ManaSymbol::Hybrid(first, second)),
        [number] => number.parse::<u32>().ok().map(ManaSymbol::Generic),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::{Color, ManaSymbol};

    use super::mana_symbol;

    #[test]
    fn test_usage() {
        assert_eq!(mana_symbol("2"), Some(ManaSymbol::Generic(2)));
        assert_eq!(mana_symbol("T"), None);
        assert_eq!(
            mana_symbol("W/U"),
            Some(ManaSymbol::Hybrid(Color::White, Color::Blue))
        );
        assert_eq!(
            mana_symbol("G/P"),
            Some(ManaSymbol::Phyrexian(Color::Green))
        );
    }
}
