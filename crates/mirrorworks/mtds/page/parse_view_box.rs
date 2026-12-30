pub fn parse_view_box(header: &str) -> (f32, f32) {
    let Some(start) = header.find("viewBox") else {
        return (100.0, 100.0);
    };
    let Some(rest) = header.get(start..) else {
        return (100.0, 100.0);
    };
    let Some(quote_start) = rest.find(['"', '\'']) else {
        return (100.0, 100.0);
    };
    let Some(quote) = rest.get(quote_start..=quote_start) else {
        return (100.0, 100.0);
    };
    let Some(after) = rest.get(quote_start.saturating_add(1)..) else {
        return (100.0, 100.0);
    };
    let Some(end) = after.find(quote) else {
        return (100.0, 100.0);
    };
    let Some(values) = after.get(..end) else {
        return (100.0, 100.0);
    };
    let mut numbers = values.split_whitespace().filter_map(|part| part.parse::<f32>().ok());
    let _ = numbers.next();
    let _ = numbers.next();
    (
        numbers.next().unwrap_or(100.0),
        numbers.next().unwrap_or(100.0),
    )
}

// no test_usage necessary
