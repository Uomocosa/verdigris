use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comment {
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub like_count: i64,
    #[serde(default)]
    pub is_pinned: bool,
    #[serde(default)]
    pub author_is_uploader: bool,
    #[serde(default)]
    pub parent: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VideoMeta {
    pub name: String,
    pub url: String,
    pub id: String,
    pub title: String,
    pub channel: Option<String>,
    pub uploader_id: Option<String>,
    pub upload_date: Option<String>,
    pub description: Option<String>,
    pub fetched_at_epoch: i64,
}
