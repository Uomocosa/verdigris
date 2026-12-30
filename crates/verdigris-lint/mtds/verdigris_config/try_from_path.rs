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
    let rules_dir = section
        .and_then(|section| section.get("rules_dir"))
        .and_then(toml::Value::as_str)
        .ok_or_else(
            || rules::verdigris_config_error::VerdigrisConfigError::MissingKey {
                path: path.to_path_buf(),
                key: "rules_dir",
            },
        )?;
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
    let rules_dir = PathBuf::from(rules_dir);
    let keywords_dir = PathBuf::from(keywords_dir);
    let quoted_dirs: Vec<PathBuf> = section
        .and_then(|section| section.get("quoted_dirs"))
        .and_then(toml::Value::as_array)
        .map_or_else(Vec::new, |dirs| {
            dirs.iter().filter_map(toml::Value::as_str).map(PathBuf::from).collect()
        });
    for (key, dir) in [("rules_dir", &rules_dir), ("keywords_dir", &keywords_dir)] {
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
    if let Some(dir) = &restrictions_dir
        && (dir.is_absolute() || dir.file_name().is_none())
    {
        return Err(
            rules::verdigris_config_error::VerdigrisConfigError::InvalidDir {
                path: path.to_path_buf(),
                key: "restrictions_dir",
                dir: dir.display().to_string(),
            },
        );
    }
    for dir in &quoted_dirs {
        if dir.is_absolute() || dir.file_name().is_none() {
            return Err(
                rules::verdigris_config_error::VerdigrisConfigError::InvalidDir {
                    path: path.to_path_buf(),
                    key: "quoted_dirs",
                    dir: dir.display().to_string(),
                },
            );
        }
    }
    Ok(rules::verdigris_config::VerdigrisConfig {
        rules_dir,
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
            "[verdigris.lint]\nrules_dir = \"crates/rule-engine/__comprehensive_rules__\"\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\nrestrictions_dir = \"crates/rule-engine/__restrictions__\"\n",
        )
        .unwrap();
        let config = try_from_path(dir.path().join("lele.toml").as_path()).unwrap();
        assert_eq!(
            config.rules_dir,
            std::path::PathBuf::from("crates/rule-engine/__comprehensive_rules__")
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
            "[verdigris.lint]\nrules_dir = \"crates/rule-engine/__comprehensive_rules__\"\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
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
            "[verdigris.lint]\nrules_dir = \"crates/rule-engine/__comprehensive_rules__\"\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\nquoted_dirs = [\"plugins/magic/vocabulary/src/terms\", \"plugins/magic/vocabulary/src/logic\"]\n",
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
            "[verdigris.lint]\nrules_dir = \"crates/rule-engine/__comprehensive_rules__\"\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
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
            "[verdigris.lint]\nrules_dir = \"crates/rule-engine/__comprehensive_rules__\"\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\nquoted_dirs = [\"/terms\"]\n",
        )
        .unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("quoted_dirs"));
    }

    #[test]
    fn missing_rules_dir_key_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("rules_dir"));
    }

    #[test]
    fn missing_keywords_dir_key_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dir = \"crates/rule-engine/__comprehensive_rules__\"\n",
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
            "[verdigris.lint]\nrules_dir = \"/rules\"\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("rules_dir"));
    }

    #[test]
    fn missing_lele_toml_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let error = try_from_path(dir.path().join("lele.toml").as_path()).unwrap_err();
        assert!(error.to_string().contains("lele.toml"));
    }
}
