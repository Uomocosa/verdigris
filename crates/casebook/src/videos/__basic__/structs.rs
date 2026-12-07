use serde::Deserialize;

use crate::videos;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct VideoEntry {
    pub name: videos::VideoName,
    pub url: String,
    #[serde(default, rename = "discarded")]
    pub is_discarded: bool,
    pub reason: Option<String>,
}
