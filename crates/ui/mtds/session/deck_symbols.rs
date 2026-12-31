pub fn deck_symbols(name: &str) -> Vec<String> {
    name.split('-')
        .filter_map(|part| match part.trim() {
            "White" => Some("W".to_owned()),
            "Blue" => Some("U".to_owned()),
            "Black" => Some("B".to_owned()),
            "Red" => Some("R".to_owned()),
            "Green" => Some("G".to_owned()),
            _ => None,
        })
        .collect()
}

// no test_usage necessary
