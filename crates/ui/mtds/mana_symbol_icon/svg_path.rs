use std::path::PathBuf;

use verdigris_rule_engine::cards::ManaSymbol;

use crate::cards;

const SYMBOL_FILES: &[&str] = &[
    "0", "1", "10", "100", "1000000", "11", "12", "13", "14", "15", "16", "17", "18", "19", "2",
    "20", "2_B", "2_G", "2_R", "2_U", "2_W", "3", "4", "5", "6", "7", "8", "9", "A", "B", "B_G",
    "B_G_P", "B_P", "B_R", "B_R_P", "C", "CHAOS", "C_B", "C_G", "C_P", "C_R", "C_U", "C_W", "D",
    "E", "G", "G_P", "G_U", "G_U_P", "G_W", "G_W_P", "H", "HR", "HW", "L", "P", "PW", "Q", "R",
    "R_G", "R_G_P", "R_P", "R_W", "R_W_P", "S", "T", "TK", "U", "U_B", "U_B_P", "U_P", "U_R",
    "U_R_P", "W", "W_B", "W_B_P", "W_P", "W_U", "W_U_P", "X", "Y", "Z", "½", "∞",
];

pub fn svg_path(symbol: ManaSymbol) -> Option<PathBuf> {
    let stem = match symbol {
        ManaSymbol::White => "W".to_owned(),
        ManaSymbol::Blue => "U".to_owned(),
        ManaSymbol::Black => "B".to_owned(),
        ManaSymbol::Red => "R".to_owned(),
        ManaSymbol::Green => "G".to_owned(),
        ManaSymbol::Colorless => "C".to_owned(),
        ManaSymbol::Generic(amount) => amount.to_string(),
        ManaSymbol::Variable(name) => format!("{name:?}"),
        ManaSymbol::Snow => "S".to_owned(),
        ManaSymbol::Hybrid(first, second) => {
            let pair = [first, second].map(cards::ManaSymbolIcon::color_code);
            [
                format!("{}_{}", pair[0], pair[1]),
                format!("{}_{}", pair[1], pair[0]),
            ]
            .into_iter()
            .find(|stem| SYMBOL_FILES.contains(&stem.as_str()))?
        }
        ManaSymbol::TwoHybrid(color) => {
            format!("2_{}", cards::ManaSymbolIcon::color_code(color))
        }
        ManaSymbol::ColorlessHybrid(color) => {
            format!("C_{}", cards::ManaSymbolIcon::color_code(color))
        }
        ManaSymbol::Phyrexian(color) => {
            format!("{}_P", cards::ManaSymbolIcon::color_code(color))
        }
        ManaSymbol::PhyrexianHybrid(first, second) => {
            let pair = [first, second].map(cards::ManaSymbolIcon::color_code);
            [
                format!("{}_{}_P", pair[0], pair[1]),
                format!("{}_{}_P", pair[1], pair[0]),
            ]
            .into_iter()
            .find(|stem| SYMBOL_FILES.contains(&stem.as_str()))?
        }
        ManaSymbol::Half(Some(color)) => {
            format!("H{}", cards::ManaSymbolIcon::color_code(color))
        }
        ManaSymbol::Half(None) => "½".to_owned(),
        ManaSymbol::Infinity => "∞".to_owned(),
    };
    SYMBOL_FILES
        .contains(&stem.as_str())
        .then(|| PathBuf::from(format!("{}{stem}.svg", cards::SYMBOL_ASSET_DIR)))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use rstest::rstest;
    use verdigris_rule_engine::cards::{Color, Cost, ManaSymbol};

    use crate::cards;

    use super::svg_path;

    #[test]
    fn test_usage() {
        assert_eq!(
            svg_path(ManaSymbol::White),
            Some(PathBuf::from(format!("{}W.svg", cards::SYMBOL_ASSET_DIR)))
        );
    }

    #[rstest]
    #[case(ManaSymbol::White, "W")]
    #[case(ManaSymbol::Blue, "U")]
    #[case(ManaSymbol::Black, "B")]
    #[case(ManaSymbol::Red, "R")]
    #[case(ManaSymbol::Green, "G")]
    #[case(ManaSymbol::Colorless, "C")]
    #[case(ManaSymbol::Generic(0), "0")]
    #[case(ManaSymbol::Generic(20), "20")]
    #[case(ManaSymbol::Generic(100), "100")]
    #[case(ManaSymbol::Generic(1_000_000), "1000000")]
    #[case(ManaSymbol::Snow, "S")]
    #[case(ManaSymbol::Hybrid(Color::White, Color::Blue), "W_U")]
    #[case(ManaSymbol::Hybrid(Color::Black, Color::Red), "B_R")]
    #[case(ManaSymbol::TwoHybrid(Color::Green), "2_G")]
    #[case(ManaSymbol::ColorlessHybrid(Color::White), "C_W")]
    #[case(ManaSymbol::Phyrexian(Color::Green), "G_P")]
    #[case(ManaSymbol::PhyrexianHybrid(Color::White, Color::Blue), "W_U_P")]
    #[case(ManaSymbol::Half(Some(Color::White)), "HW")]
    #[case(ManaSymbol::Half(Some(Color::Red)), "HR")]
    #[case(ManaSymbol::Half(None), "½")]
    #[case(ManaSymbol::Infinity, "∞")]
    fn every_symbol_with_a_committed_file_maps_to_it(
        #[case] symbol: ManaSymbol,
        #[case] stem: &str,
    ) {
        assert_eq!(
            svg_path(symbol),
            Some(PathBuf::from(format!(
                "{}{stem}.svg",
                cards::SYMBOL_ASSET_DIR
            )))
        );
    }

    #[test]
    fn variable_symbol_uses_its_printed_letter() {
        let [symbol] = Cost::default()
            .with_variable()
            .printed_symbols()
            .try_into()
            .expect("one variable symbol");
        assert_eq!(
            svg_path(symbol),
            Some(PathBuf::from(format!("{}X.svg", cards::SYMBOL_ASSET_DIR)))
        );
    }

    #[test]
    fn hybrid_pairs_resolve_in_either_order() {
        assert_eq!(
            svg_path(ManaSymbol::Hybrid(Color::Blue, Color::White)),
            svg_path(ManaSymbol::Hybrid(Color::White, Color::Blue))
        );
        assert_eq!(
            svg_path(ManaSymbol::PhyrexianHybrid(Color::Red, Color::Black)),
            svg_path(ManaSymbol::PhyrexianHybrid(Color::Black, Color::Red))
        );
    }

    #[test]
    fn uncommitted_symbols_have_no_path() {
        assert_eq!(svg_path(ManaSymbol::Generic(21)), None);
        assert_eq!(svg_path(ManaSymbol::Half(Some(Color::Blue))), None);
        assert_eq!(svg_path(ManaSymbol::Half(Some(Color::Black))), None);
        assert_eq!(svg_path(ManaSymbol::Half(Some(Color::Green))), None);
    }
}
