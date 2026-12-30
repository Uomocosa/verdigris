use std::path::Path;
use std::path::PathBuf;

use lele_lint::Project;

use crate::rules;

pub fn configured_dir(project: &Project, configured: &Path) -> Option<PathBuf> {
    let config_dir =
        rules::verdigris_config::VerdigrisConfig::config_dir_for(&project.config_base());
    let absolute = std::path::absolute(config_dir.join(configured)).ok()?;
    if !project.src_dir.as_os_str().is_empty()
        && let Ok(src_dir) = std::path::absolute(&project.src_dir)
        && let Ok(relative) = absolute.strip_prefix(src_dir)
    {
        return Some(relative.to_path_buf());
    }
    let root = std::path::absolute(&project.root).ok()?;
    absolute.strip_prefix(root).ok().map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use lele_lint::Project;

    use super::configured_dir;

    #[test]
    fn test_usage() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            config_dir: root.path().to_path_buf(),
            ..Project::default()
        };
        assert_eq!(
            configured_dir(&project, std::path::Path::new("__comprehensive_rules__")),
            Some(PathBuf::from("__comprehensive_rules__"))
        );
    }

    #[test]
    fn src_dir_files_are_relative_to_src() {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("src");
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"src/keywords\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            src_dir: src,
            config_dir: root.path().to_path_buf(),
            ..Project::default()
        };
        assert_eq!(
            configured_dir(&project, std::path::Path::new("src/keywords")),
            Some(PathBuf::from("keywords"))
        );
    }

    #[test]
    fn dirs_outside_the_crate_are_not_configured() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"crates/other/__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().join("crates").join("demo"),
            config_dir: root.path().to_path_buf(),
            ..Project::default()
        };
        assert_eq!(
            configured_dir(
                &project,
                std::path::Path::new("crates/other/__comprehensive_rules__")
            ),
            None
        );
    }
}
