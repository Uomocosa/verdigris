use std::path::Path;
use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;
use lele_lint::WorkspaceConfig;

use crate::rules;

#[derive(Debug)]
pub struct VerdigrisConfig {
    pub rules_dirs: Vec<PathBuf>,
    pub keywords_dir: PathBuf,
    pub restrictions_dir: Option<PathBuf>,
    pub quoted_dirs: Vec<PathBuf>,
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
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::VerdigrisConfig;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"crates/rule-engine/__comprehensive_rules__\"]\nkeywords_dir = \"plugins/magic/vocabulary/__keywords__\"\nrestrictions_dir = \"crates/rule-engine/__restrictions__\"\n",
        )
        .unwrap();
        let config = VerdigrisConfig::try_from(dir.path().join("lele.toml").as_path()).unwrap();
        assert_eq!(
            config.rules_dirs,
            vec![PathBuf::from("crates/rule-engine/__comprehensive_rules__")]
        );
        assert_eq!(
            config.keywords_dir,
            PathBuf::from("plugins/magic/vocabulary/__keywords__")
        );
        assert_eq!(config.quoted_dirs, Vec::<PathBuf>::new());
        assert_eq!(
            config.restrictions_dir,
            Some(PathBuf::from("crates/rule-engine/__restrictions__"))
        );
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
