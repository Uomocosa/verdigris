pub fn parse_view_box(header: &str) -> Option<(f32, f32, f32, f32)> {
    let start = header.find("viewBox")?;
    let rest = header.get(start..)?;
    let quote_start = rest.find(['"', '\''])?;
    let quote = rest.get(quote_start..=quote_start)?;
    let after = rest.get(quote_start.saturating_add(1)..)?;
    let end = after.find(quote)?;
    let values = after.get(..end)?;
    let mut numbers = values.split_whitespace().filter_map(|part| part.parse::<f32>().ok());
    Some((
        numbers.next()?,
        numbers.next()?,
        numbers.next()?,
        numbers.next()?,
    ))
}

// no test_usage necessary
