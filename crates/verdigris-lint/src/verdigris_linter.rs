use std::path::Path;

use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use derive_more::DerefMut;
use lele_lint::Error;
use lele_lint::ErrorFormat;
use lele_lint::Linter;
use lele_lint::Project;

use crate::rules;

#[derive(Deref, DerefMut)]
pub struct VerdigrisLinter(pub Linter);

impl Default for VerdigrisLinter {
    fn default() -> Self {
        Self::from(ErrorFormat::Clippy)
    }
}

#[atomic_delegates]
impl From<ErrorFormat> for VerdigrisLinter {
    fn from(error_format: ErrorFormat) -> Self {}
}

#[atomic_delegates]
impl VerdigrisLinter {
    pub fn include_rule_roots(project: &mut Project, config_dir: &Path) -> Result<(), Error> {}
}

#[atomic_delegates]
impl VerdigrisLinter {
    pub(crate) fn keyword_files(project: &Project) -> Vec<lele_lint::Entry> {}
    pub(crate) fn configured_dir(
        project: &Project,
        configured: &Path,
    ) -> Option<std::path::PathBuf> {
    }
    pub(crate) fn configured_dirs(
        project: &Project,
        configured: &[std::path::PathBuf],
    ) -> Vec<std::path::PathBuf> {
    }
    pub(crate) fn load_verdigris_config(
        project: &Project,
        code: &'static str,
    ) -> Result<rules::verdigris_config::VerdigrisConfig, Vec<lele_lint::RuleViolation>> {
    }
}

#[cfg(test)]
mod tests {
    use super::VerdigrisLinter;
    use lele_lint::ErrorFormat;

    #[test]
    fn test_usage() {
        let linter = VerdigrisLinter::from(ErrorFormat::Clippy);
        assert!(linter.rules.iter().any(|rule| rule.code().starts_with("LELE0")));
        assert!(linter.rules.iter().any(|rule| rule.code().starts_with("LELEBEVY")));
        assert!(linter.rules.iter().any(|rule| rule.code().starts_with("LELEGPUI")));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG001"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG002"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG003"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG004"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG005"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG006"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG007"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG014"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG015"));
    }
}
