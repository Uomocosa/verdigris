use std::path::Path;
use std::path::PathBuf;

use crate::rules;

pub fn try_from_path(
    path: &Path,
) -> Result<
    rules::verdigris_config::VerdigrisConfig,
    rules::verdigris_config_error::VerdigrisConfigError,
> {
    let content = std::fs::read_to_string(path).map_err(|source| {
        rules::verdigris_config_error::VerdigrisConfigError::LeleUnreadable {
            path: path.to_path_buf(),
            source,
        }
    })?;
    let table: toml::Value = content.parse().map_err(|source| {
        rules::verdigris_config_error::VerdigrisConfigError::BadTable {
            path: path.to_path_buf(),
            source,
        }
    })?;
    let section = table.get("verdigris").and_then(|section| section.get("lint"));
    let rules_dirs_value =
        section.and_then(|section| section.get("rules_dirs")).ok_or_else(|| {
            rules::verdigris_config_error::VerdigrisConfigError::MissingKey {
                path: path.to_path_buf(),
                key: "rules_dirs",
            }
        })?;
    let invalid_rules_dirs = || rules::verdigris_config_error::VerdigrisConfigError::InvalidDirs {
        path: path.to_path_buf(),
        key: "rules_dirs",
        dir: rules_dirs_value.to_string(),
    };
    let rules_dirs_array = rules_dirs_value
        .as_array()
        .filter(|dirs| !dirs.is_empty())
        .ok_or_else(invalid_rules_dirs)?;
    let mut rules_dirs = Vec::new();
    for dir in rules_dirs_array {
        rules_dirs.push(PathBuf::from(dir.as_str().ok_or_else(invalid_rules_dirs)?));
    }
    let keywords_dir = section
        .and_then(|section| section.get("keywords_dir"))
        .and_then(toml::Value::as_str)
        .ok_or_else(
            || rules::verdigris_config_error::VerdigrisConfigError::MissingKey {
                path: path.to_path_buf(),
                key: "keywords_dir",
            },
        )?;
    let restrictions_dir: Option<PathBuf> = section
        .and_then(|section| section.get("restrictions_dir"))
        .and_then(toml::Value::as_str)
        .map(PathBuf::from);
    let keywords_dir = PathBuf::from(keywords_dir);
    let quoted_dirs: Vec<PathBuf> = section
        .and_then(|section| section.get("quoted_dirs"))
        .and_then(toml::Value::as_array)
        .map_or_else(Vec::new, |dirs| {
            dirs.iter().filter_map(toml::Value::as_str).map(PathBuf::from).collect()
        });
    let mut checked_dirs: Vec<(&'static str, &PathBuf)> =
        rules_dirs.iter().map(|dir| ("rules_dirs", dir)).collect();
    checked_dirs.push(("keywords_dir", &keywords_dir));
    if let Some(dir) = &restrictions_dir {
        checked_dirs.push(("restrictions_dir", dir));
    }
    checked_dirs.extend(quoted_dirs.iter().map(|dir| ("quoted_dirs", dir)));
    for (key, dir) in checked_dirs {
        if dir.is_absolute() || dir.file_name().is_none() {
            return Err(
                rules::verdigris_config_error::VerdigrisConfigError::InvalidDir {
                    path: path.to_path_buf(),
                    key,
                    dir: dir.display().to_string(),
                },
            );
        }
    }
    Ok(rules::verdigris_config::VerdigrisConfig {
        rules_dirs,
        keywords_dir,
        restrictions_dir,
        quoted_dirs,
    })
}

#[cfg(test)]
mod tests {
    use super::try_from_path;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"crates/rule-engine/__comprehensive_rules__\"]\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\nrestrictions_dir = \"crates/rule-engine/__restrictions__\"\n",
        )
        .unwrap();
        let config = try_from_path(dir.path().join("lele.toml").as_path()).unwrap();
        assert_eq!(
            config.rules_dirs,
            vec![std::path::PathBuf::from(
                "crates/rule-engine/__comprehensive_rules__"
            )]
        );
        assert_eq!(
            config.keywords_dir,
            std::path::PathBuf::from("plugins/magic/vocabulary/__keywords__")
        );
        assert_eq!(
            config.restrictions_dir,
            Some(std::path::PathBuf::from(
                "crates/rule-engine/__restrictions__"
            ))
        );
    }

    #[test]
    fn restrictions_dir_defaults_to_none() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"crates/rule-engine/__comprehensive_rules__\"]\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let config = try_from_path(dir.path().join("lele.toml").as_path()).unwrap();
        assert_eq!(config.restrictions_dir, None);
    }

    #[test]
    fn quoted_dirs_are_parsed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"crates/rule-engine/__comprehensive_rules__\"]\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\nquoted_dirs = [\"plugins/magic/vocabulary/src/terms\", \"plugins/magic/vocabulary/src/logic\"]\n",
        )
        .unwrap();
        let config = try_from_path(dir.path().join("lele.toml").as_path()).unwrap();
        assert_eq!(
            config.quoted_dirs,
            vec![
                std::path::PathBuf::from("plugins/magic/vocabulary/src/terms"),
                std::path::PathBuf::from("plugins/magic/vocabulary/src/logic")
            ]
        );
    }

    #[test]
    fn quoted_dirs_default_to_empty() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"crates/rule-engine/__comprehensive_rules__\"]\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let config = try_from_path(dir.path().join("lele.toml").as_path()).unwrap();
        assert_eq!(config.quoted_dirs, Vec::<std::path::PathBuf>::new());
    }

    #[test]
    fn absolute_quoted_dir_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"crates/rule-engine/__comprehensive_rules__\"]\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\nquoted_dirs = [\"/terms\"]\n",
        )
        .unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("quoted_dirs"));
    }

    #[test]
    fn missing_rules_dirs_key_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("rules_dirs"));
    }

    #[test]
    fn several_rules_dirs_are_parsed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"crates/rule-engine/__comprehensive_rules__\", \"plugins/magic/rules/__comprehensive_rules__\"]\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let config = try_from_path(dir.path().join("lele.toml").as_path()).unwrap();
        assert_eq!(
            config.rules_dirs,
            vec![
                std::path::PathBuf::from("crates/rule-engine/__comprehensive_rules__"),
                std::path::PathBuf::from("plugins/magic/rules/__comprehensive_rules__")
            ]
        );
    }

    #[test]
    fn old_rules_dir_key_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dir = \"__comprehensive_rules__\"\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("rules_dirs"));
    }

    #[test]
    fn rules_dirs_as_a_string_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = \"__comprehensive_rules__\"\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("rules_dirs"));
    }

    #[test]
    fn empty_rules_dirs_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = []\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("rules_dirs"));
    }

    #[test]
    fn missing_keywords_dir_key_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"crates/rule-engine/__comprehensive_rules__\"]\n",
        )
        .unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("keywords_dir"));
    }

    #[test]
    fn absolute_dir_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"/rules\"]\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("rules_dirs"));
    }

    #[test]
    fn missing_lele_toml_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("lele.toml"));
    }
}
