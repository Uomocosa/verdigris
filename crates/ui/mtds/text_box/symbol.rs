use crate::cards;

pub fn symbol(token: &str) -> cards::PrintedSymbol {
    if token == "T" {
        return cards::PrintedSymbol::Tap;
    }
    cards::TextBox::mana_symbol(token).map_or_else(
        || cards::PrintedSymbol::Unparsed(token.to_owned()),
        cards::PrintedSymbol::Mana,
    )
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::ManaSymbol;

    use crate::cards;

    use super::symbol;

    #[test]
    fn test_usage() {
        assert!(matches!(symbol("T"), cards::PrintedSymbol::Tap));
        assert!(matches!(
            symbol("G"),
            cards::PrintedSymbol::Mana(ManaSymbol::Green)
        ));
        assert!(matches!(symbol("q"), cards::PrintedSymbol::Unparsed(_)));
    }
}
