use std::fs;
use std::path::Path;

use crate::settings;

pub fn save(settings: &settings::Settings, path: &Path) -> Result<(), settings::Error> {
    let text = toml::to_string_pretty(settings).map_err(settings::Error::Encode)?;
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(settings::Error::Write)?;
    }
    let temp = path.with_extension("toml.tmp");
    fs::write(&temp, text).map_err(settings::Error::Write)?;
    fs::rename(&temp, path).map_err(settings::Error::Write)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::settings;

    use super::save;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("verdigris").join("settings.toml");
        let settings = settings::Settings::default();
        save(&settings, &path).unwrap();
        let written = fs::read_to_string(&path).unwrap();
        assert!(written.contains("[images]"));
        assert!(!path.with_extension("toml.tmp").exists());
        match settings::Settings::load(&path) {
            settings::SettingsLoad::Loaded(loaded) => assert_eq!(loaded, settings),
            other => panic!("expected Loaded, got {other:?}"),
        }
    }

    #[test]
    fn saving_replaces_an_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.toml");
        fs::write(&path, "old contents").unwrap();
        let settings = settings::Settings {
            images: settings::ImageSettings {
                download: settings::DownloadMode::Never,
            },
        };
        save(&settings, &path).unwrap();
        let written = fs::read_to_string(&path).unwrap();
        assert!(written.contains("download = \"never\""));
    }
}
