use std::path::Path;
use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;
use lele_lint::Project;

#[derive(Debug)]
pub struct DefinitionDirs {
    pub definitions: PathBuf,
    pub logic: PathBuf,
    pub definition_mtds: PathBuf,
}

#[atomic_delegates]
impl DefinitionDirs {
    pub fn try_from_keywords_dir(project: &Project, keywords_dir: &Path) -> Option<Self> {}
}

// no test_usage necessary
