use verdigris_rule_engine::cards::ManaSymbol;

use crate::cards;

pub fn symbol_name(symbol: ManaSymbol) -> String {
    cards::ManaSymbolIcon::svg_path(symbol)
        .and_then(|path| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))
        .unwrap_or_else(|| cards::ManaSymbolIcon::label(symbol))
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::ManaSymbol;

    use super::symbol_name;

    #[test]
    fn test_usage() {
        assert_eq!(symbol_name(ManaSymbol::Green), "G");
        assert_eq!(symbol_name(ManaSymbol::Generic(3)), "3");
    }
}
