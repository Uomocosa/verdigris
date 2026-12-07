use std::path::{Path, PathBuf};

use atomic_delegate_macros::atomic_delegates;
use gpui::Global;
use serde::{Deserialize, Serialize};

use crate::settings;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Settings {
    #[serde(default)]
    pub images: settings::ImageSettings,
}

impl Global for Settings {}

#[rustfmt::skip]
impl Settings {
    #[must_use] pub fn settings_path() -> Option<PathBuf> { dirs::config_dir().map(|dir| dir.join("verdigris").join("settings.toml")) }
}

#[atomic_delegates]
impl Settings {
    #[must_use]
    pub fn load(path: &Path) -> settings::SettingsLoad {}

    pub fn save(&self, path: &Path) -> Result<(), settings::Error> {}
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::settings;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("verdigris").join("settings.toml");
        let settings = settings::Settings::default();
        settings.save(&path).unwrap();
        match settings::Settings::load(&path) {
            settings::SettingsLoad::Loaded(loaded) => assert_eq!(loaded, settings),
            other => panic!("expected Loaded, got {other:?}"),
        }
    }

    #[rstest]
    #[case(settings::DownloadMode::AsIPlay, "as_i_play")]
    #[case(settings::DownloadMode::DecksNow, "decks_now")]
    #[case(settings::DownloadMode::Never, "never")]
    fn download_mode_uses_snake_case_names(
        #[case] download: settings::DownloadMode,
        #[case] text: &str,
    ) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        let settings = settings::Settings {
            images: settings::ImageSettings { download },
        };
        settings.save(&path).unwrap();
        let written = std::fs::read_to_string(&path).unwrap();
        assert!(
            written.contains(&format!("download = \"{text}\"")),
            "{written}"
        );
        match settings::Settings::load(&path) {
            settings::SettingsLoad::Loaded(loaded) => assert_eq!(loaded, settings),
            other => panic!("expected Loaded, got {other:?}"),
        }
    }
}
