use crate::ManaCostSymbol;

use crate::cards;

pub fn symbol_name(symbol: ManaCostSymbol) -> String {
    let label = cards::ManaSymbolIcon::label(&symbol);
    cards::ManaSymbolIcon::svg_path(symbol)
        .and_then(|path| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))
        .unwrap_or(label)
}

#[cfg(test)]
mod tests {
    use crate::ManaCostSymbol;

    use super::symbol_name;

    #[test]
    fn test_usage() {
        assert_eq!(symbol_name(ManaCostSymbol::Green), "G");
        assert_eq!(symbol_name(ManaCostSymbol::Generic(3)), "3");
    }
}
