use std::fs;
use std::path::Path;

use crate::settings;

pub fn load(path: &Path) -> settings::SettingsLoad {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return settings::SettingsLoad::Missing;
        }
        Err(error) => {
            return settings::SettingsLoad::Unreadable(
                settings::Settings::default(),
                settings::Error::Read(error),
            );
        }
    };
    match toml::from_str::<settings::Settings>(&text) {
        Ok(parsed) => settings::SettingsLoad::Loaded(parsed),
        Err(error) => settings::SettingsLoad::Unreadable(
            settings::Settings::default(),
            settings::Error::Parse(error),
        ),
    }
}

#[cfg(test)]
mod tests {
    use crate::settings;

    use super::load;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        assert!(matches!(load(&path), settings::SettingsLoad::Missing));
    }

    #[test]
    fn garbage_is_unreadable_with_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        std::fs::write(&path, "[images\nthis is not toml").unwrap();
        match load(&path) {
            settings::SettingsLoad::Unreadable(settings, error) => {
                assert_eq!(settings, settings::Settings::default());
                assert!(error.to_string().contains("could not parse"));
            }
            other => panic!("expected Unreadable, got {other:?}"),
        }
    }

    #[test]
    fn unreadable_file_returns_defaults_and_the_error() {
        let dir = tempfile::tempdir().unwrap();
        match load(dir.path()) {
            settings::SettingsLoad::Unreadable(settings, error) => {
                assert_eq!(settings, settings::Settings::default());
                assert!(error.to_string().contains("could not read"));
            }
            other => panic!("expected Unreadable, got {other:?}"),
        }
    }

    #[test]
    fn partial_file_uses_download_default() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        std::fs::write(&path, "[images]\n").unwrap();
        match load(&path) {
            settings::SettingsLoad::Loaded(settings) => {
                assert_eq!(settings.images.download, settings::DownloadMode::AsIPlay);
            }
            other => panic!("expected Loaded, got {other:?}"),
        }
    }
}
