use std::path::PathBuf;

use lele_lint::Project;

use crate::verdigris_linter::VerdigrisLinter;

pub fn configured_dirs(project: &Project, configured: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for dir in configured {
        if let Some(dir) = VerdigrisLinter::configured_dir(project, dir.as_path())
            && !dirs.contains(&dir)
        {
            dirs.push(dir);
        }
    }
    dirs
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use lele_lint::Project;

    use super::configured_dirs;

    #[test]
    fn test_usage() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\", \"other_rules\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            config_dir: root.path().to_path_buf(),
            ..Project::default()
        };
        assert_eq!(
            configured_dirs(
                &project,
                &[
                    PathBuf::from("__comprehensive_rules__"),
                    PathBuf::from("other_rules"),
                    PathBuf::from("__comprehensive_rules__")
                ]
            ),
            vec![
                PathBuf::from("__comprehensive_rules__"),
                PathBuf::from("other_rules")
            ]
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
            configured_dirs(
                &project,
                &[PathBuf::from("crates/other/__comprehensive_rules__")]
            ),
            Vec::<PathBuf>::new()
        );
    }

    #[test]
    fn empty_list_is_empty() {
        let root = tempfile::tempdir().unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            config_dir: root.path().to_path_buf(),
            ..Project::default()
        };
        assert_eq!(configured_dirs(&project, &[]), Vec::<PathBuf>::new());
    }
}
