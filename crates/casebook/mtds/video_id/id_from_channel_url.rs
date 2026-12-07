pub fn id_from_channel_url(url: &str) -> Option<String> {
    let remainder = url
        .split_once("/shorts/")
        .or_else(|| url.split_once("youtu.be/"))
        .or_else(|| url.split_once("?v="))
        .map(|(_, remainder)| remainder)?;
    let id = remainder.split(['?', '&', '/', '#']).next()?;
    if id.is_empty()
        || !id.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
    {
        return None;
    }
    Some(id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::id_from_channel_url;

    #[test]
    fn test_usage() {
        assert_eq!(
            id_from_channel_url("https://www.youtube.com/shorts/wCQObQeRedQ"),
            Some(String::from("wCQObQeRedQ"))
        );
    }
}
