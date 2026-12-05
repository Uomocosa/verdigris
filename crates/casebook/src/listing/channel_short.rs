use serde::Deserialize;

use crate::CasebookError;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ChannelShort {
    pub id: String,
    pub url: String,
    pub title: String,
}

impl TryFrom<&str> for ChannelShort {
    type Error = CasebookError;

    #[rustfmt::skip]
    fn try_from(line: &str) -> Result<Self, Self::Error> { Ok(serde_json::from_str(line)?) }
}

#[cfg(test)]
mod tests {
    use super::ChannelShort;

    #[test]
    fn test_usage() {
        let line = r#"{"title": "A $40 reason to #buysingles", "id": "wCQObQeRedQ", "url": "https://www.youtube.com/shorts/wCQObQeRedQ", "duration": 42}"#;
        let short = ChannelShort::try_from(line).unwrap();
        assert_eq!(short.id, "wCQObQeRedQ");
        assert_eq!(short.title, "A $40 reason to #buysingles");
        assert_eq!(short.url, "https://www.youtube.com/shorts/wCQObQeRedQ");
    }
}
