use crate::fetch;

pub fn to_text(vtt: &fetch::Vtt) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in vtt.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with("WEBVTT")
            || trimmed.starts_with("Kind:")
            || trimmed.starts_with("Language:")
            || trimmed.contains("-->")
            || trimmed.chars().all(|character| character.is_ascii_digit())
        {
            continue;
        }
        let without_tags: String = trimmed
            .split('<')
            .map(|part| part.split_once('>').map_or(part, |(_, tail)| tail))
            .collect();
        let plain = without_tags.split_whitespace().collect::<Vec<&str>>().join(" ");
        if plain.is_empty() || plain.chars().all(|character| character.is_ascii_digit()) {
            continue;
        }
        if lines.last().is_some_and(|previous| previous == &plain) {
            continue;
        }
        lines.push(plain);
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::to_text;
    use crate::fetch;

    #[test]
    fn test_usage() {
        let vtt = fetch::Vtt::from(String::from(
            "WEBVTT\n\n1\n00:00:01.000 --> 00:00:02.000\n<c>Hello</c>\n",
        ));
        assert_eq!(to_text(&vtt), "Hello\n");
    }

    #[test]
    fn drops_timings_tags_and_repeated_auto_sub_lines() {
        let vtt = fetch::Vtt::from(String::from(
            "WEBVTT\nKind: captions\nLanguage: en\n\n\
             1\n00:00:01.000 --> 00:00:02.000\n<c>But why would I buy</c>\n\n\
             2\n00:00:02.000 --> 00:00:03.000\n<00:00:02.000><c>But why would I buy</c>\n\n\
             3\n00:00:03.000 --> 00:00:04.000\n<c>the specific card I want?</c>\n",
        ));
        assert_eq!(
            to_text(&vtt),
            "But why would I buy\nthe specific card I want?\n"
        );
    }
}
