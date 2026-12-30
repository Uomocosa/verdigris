pub fn pieces_of(word: &str) -> Vec<(bool, String)> {
    let mut pieces = Vec::new();
    let mut rest = word;
    while !rest.is_empty() {
        if let Some(stripped) = rest.strip_prefix('{')
            && let Some(end) = stripped.find('}')
        {
            pieces.push((true, stripped.get(..end).unwrap_or("").to_owned()));
            rest = stripped.get(end.saturating_add(1)..).unwrap_or("");
            continue;
        }
        let end = rest.find('{').unwrap_or(rest.len());
        pieces.push((false, rest.get(..end).unwrap_or("").to_owned()));
        rest = rest.get(end..).unwrap_or("");
    }
    pieces
}

// no test_usage necessary
