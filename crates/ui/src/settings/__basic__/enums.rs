use serde::{Deserialize, Serialize};

use crate::settings;

#[derive(Debug)]
pub enum SettingsLoad {
    Missing,
    Loaded(settings::Settings),
    Unreadable(settings::Settings, settings::Error),
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadMode {
    #[default]
    AsIPlay,
    DecksNow,
    Never,
}
