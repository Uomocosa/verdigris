pub fn flavor_cleaned(hard: &str) -> (String, Vec<(usize, usize)>) {
    let mut cleaned = String::with_capacity(hard.len());
    let mut ranges = Vec::new();
    let mut start: Option<usize> = None;
    for character in hard.chars() {
        if character == '*' {
            match start.take() {
                Some(from) => ranges.push((from, cleaned.len())),
                None => start = Some(cleaned.len()),
            }
        } else {
            cleaned.push(character);
        }
    }
    if let Some(from) = start {
        ranges.push((from, cleaned.len()));
    }
    (cleaned, ranges)
}

// no test_usage necessary
