pub fn words_of(cleaned: &str) -> Vec<(usize, String)> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut current_start = 0_usize;
    for (index, character) in cleaned.char_indices() {
        if character.is_whitespace() {
            if !current.is_empty() {
                words.push((current_start, std::mem::take(&mut current)));
            }
        } else {
            if current.is_empty() {
                current_start = index;
            }
            current.push(character);
        }
    }
    if !current.is_empty() {
        words.push((current_start, current));
    }
    words
}

// no test_usage necessary
