pub fn typographic(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut previous: Option<char> = None;
    for character in text.chars() {
        let opens = previous.is_none_or(|before| {
            before.is_whitespace() || matches!(before, '(' | '\u{2014}' | '\u{2018}' | '\u{201c}')
        });
        let mapped = match character {
            '\'' => {
                if opens {
                    '\u{2018}'
                } else {
                    '\u{2019}'
                }
            }
            '"' => {
                if opens {
                    '\u{201c}'
                } else {
                    '\u{201d}'
                }
            }
            other => other,
        };
        out.push(mapped);
        previous = Some(mapped);
    }
    out
}

// no test_usage necessary
