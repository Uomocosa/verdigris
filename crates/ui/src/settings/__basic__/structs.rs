use serde::{Deserialize, Serialize};

use crate::settings;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ImageSettings {
    #[serde(default)]
    pub download: settings::DownloadMode,
}
