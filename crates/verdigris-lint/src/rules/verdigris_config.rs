use std::path::Path;
use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;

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
}
