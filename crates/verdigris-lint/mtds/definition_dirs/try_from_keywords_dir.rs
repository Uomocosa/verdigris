use std::path::Path;

use lele_lint::Project;

use crate::rules;
use crate::rules::definition_dirs::DefinitionDirs;

pub fn try_from_keywords_dir(project: &Project, keywords_dir: &Path) -> Option<DefinitionDirs> {
    let config_dir =
        rules::verdigris_config::VerdigrisConfig::config_dir_for(&project.config_base());
    let keywords = config_dir.join(keywords_dir);
    let src = keywords.parent()?;
    Some(DefinitionDirs {
        definitions: src.join("definitions"),
        logic: src.join("logic"),
        definition_mtds: src.parent()?.join("mtds").join("definition"),
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use lele_lint::Project;

    use super::try_from_keywords_dir;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let project = Project {
            config_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        let dirs =
            try_from_keywords_dir(&project, Path::new("plugins/magic/vocabulary/src/keywords"))
                .unwrap();
        assert_eq!(
            dirs.definitions,
            dir.path().join("plugins/magic/vocabulary/src/definitions")
        );
        assert_eq!(
            dirs.logic,
            dir.path().join("plugins/magic/vocabulary/src/logic")
        );
        assert_eq!(
            dirs.definition_mtds,
            dir.path().join("plugins/magic/vocabulary/mtds/definition")
        );
    }
}
