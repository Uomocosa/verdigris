use std::path::Path;
use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;
use lele_lint::WorkspaceConfig;

use crate::rules;

#[derive(Debug)]
pub struct VerdigrisConfig {
    pub rules_dir: PathBuf,
    pub keywords_dir: PathBuf,
}

#[atomic_delegates]
impl TryFrom<&Path> for VerdigrisConfig {
    type Error = rules::verdigris_config_error::VerdigrisConfigError;
    fn try_from(path: &Path) -> Result<Self, Self::Error> {}
}

#[rustfmt::skip]
impl VerdigrisConfig {
    #[must_use]
    pub fn config_dir_for(start: &Path) -> PathBuf { WorkspaceConfig::find_start(start).map_or_else(|_| start.to_path_buf(), |(_, dir)| dir) }
    pub fn rules_name(&self) -> &Path { self.rules_dir.file_name().map_or(self.rules_dir.as_path(), Path::new) }
    pub fn keywords_name(&self) -> &Path { self.keywords_dir.file_name().map_or(self.keywords_dir.as_path(), Path::new) }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;

    use super::VerdigrisConfig;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dir = \"crates/rule-engine/__rules__\"\nkeywords_dir = \"crates/vocabulary/__keywords__\"\n",
        )
        .unwrap();
        let config = VerdigrisConfig::try_from(dir.path().join("lele.toml").as_path()).unwrap();
        assert_eq!(
            config.rules_dir,
            PathBuf::from("crates/rule-engine/__rules__")
        );
        assert_eq!(
            config.keywords_dir,
            PathBuf::from("crates/vocabulary/__keywords__")
        );
        assert_eq!(config.rules_name(), Path::new("__rules__"));
        assert_eq!(config.keywords_name(), Path::new("__keywords__"));
    }

    #[test]
    fn workspace_config_dir_resolves_to_the_workspace_root() {
        let root = tempfile::tempdir().unwrap();
        let member = root.path().join("crates").join("demo");
        std::fs::create_dir_all(&member).unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[workspace]\nmembers = [\"crates/demo\"]\n",
        )
        .unwrap();
        std::fs::write(member.join("lele.toml"), "[package]\n").unwrap();
        assert_eq!(
            VerdigrisConfig::config_dir_for(&member),
            root.path().to_path_buf()
        );
    }

    #[test]
    fn legacy_config_without_workspace_reads_the_given_config_file() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("lele.toml"), "[lele.project]\n").unwrap();
        assert_eq!(
            VerdigrisConfig::config_dir_for(root.path()),
            root.path().to_path_buf()
        );
    }

    #[test]
    fn missing_config_file_reads_the_given_config_file() {
        let root = tempfile::tempdir().unwrap();
        let member = root.path().join("crates").join("demo");
        assert_eq!(VerdigrisConfig::config_dir_for(&member), member);
    }
}
