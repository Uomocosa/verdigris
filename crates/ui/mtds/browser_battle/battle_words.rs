#[cfg(test)]
pub fn battle_words(boot_number: u64) -> String {
    let thread = std::thread::current();
    let last = thread.name().unwrap_or("").rsplit(':').next().unwrap_or("");
    let words = last.strip_prefix("browser_battle_").unwrap_or(last).replace('_', " ");
    let words = if words.is_empty() {
        "browser battle".to_owned()
    } else {
        words
    };
    if boot_number == 0 {
        words
    } else {
        format!("{words} {}", boot_number.saturating_add(1))
    }
}

// no test_usage necessary
