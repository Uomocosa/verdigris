use atomic_delegate_macros::atomic_delegates;
use serde::Deserialize;

use crate::CasebookError;
use crate::fetch;
use crate::videos;

#[derive(Debug, Deserialize)]
pub struct InfoJson {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub channel: Option<String>,
    #[serde(default)]
    pub uploader_id: Option<String>,
    #[serde(default)]
    pub upload_date: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub epoch: i64,
    #[serde(default)]
    pub comments: Vec<fetch::Comment>,
}

impl TryFrom<&str> for InfoJson {
    type Error = CasebookError;

    #[rustfmt::skip]
    fn try_from(text: &str) -> Result<Self, Self::Error> { Ok(serde_json::from_str(text)?) }
}

#[atomic_delegates]
impl InfoJson {
    pub fn to_meta(&self, name: &videos::VideoName, url: &str) -> fetch::VideoMeta {}
}

#[cfg(test)]
mod tests {
    use super::InfoJson;

    #[test]
    fn test_usage() {
        let text = r#"{"id":"abc123","title":"A $40 reason","epoch":7,"comments":[{"author":"@zerodono","text":"But why would I buy?","like_count":14,"is_pinned":false,"author_is_uploader":false,"parent":"root"}]}"#;
        let info = InfoJson::try_from(text).unwrap();
        assert_eq!(info.id, "abc123");
        assert_eq!(info.title, "A $40 reason");
        assert_eq!(info.epoch, 7);
        assert_eq!(info.comments.len(), 1);
        assert_eq!(info.comments[0].author, "@zerodono");
        assert_eq!(info.comments[0].text, "But why would I buy?");
        assert_eq!(info.comments[0].like_count, 14);
        assert!(!info.comments[0].is_pinned);
        assert!(!info.comments[0].author_is_uploader);
        assert_eq!(info.comments[0].parent, "root");
    }
}
