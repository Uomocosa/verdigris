use std::collections::HashSet;

use lele_lint::Entry;
use lele_lint::EntryKind;
use lele_lint::Project;
use lele_lint::config;

use crate::rules;
use crate::verdigris_linter::VerdigrisLinter;

pub fn keyword_files(project: &Project) -> Vec<Entry> {
    let dir = rules::verdigris_config::VerdigrisConfig::config_dir_for(&project.config_base());
    let lele_path = dir.join(config::CONFIG_FILENAME);
    let Ok(verdigris) = rules::verdigris_config::VerdigrisConfig::try_from(lele_path.as_path())
    else {
        return Vec::new();
    };
    let Some(prefix) = VerdigrisLinter::configured_dir(project, &verdigris.keywords_dir) else {
        return Vec::new();
    };
    let root = dir.join(&verdigris.keywords_dir);
    let Ok(dir) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    let known: HashSet<&std::path::Path> =
        project.entries.iter().map(|entry| entry.relative_path.as_path()).collect();
    let mut files = Vec::new();
    for entry in dir {
        let Ok(entry) = entry else {
            continue;
        };
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name() else {
            continue;
        };
        let relative_path = prefix.join(name);
        if known.contains(relative_path.as_path()) {
            continue;
        }
        files.push(Entry {
            relative_path,
            absolute_path: path,
            kind: EntryKind::File,
        });
    }
    files.sort_by(|one, other| one.relative_path.cmp(&other.relative_path));
    files
}

#[cfg(test)]
mod tests {
    use crate::verdigris_linter::VerdigrisLinter;
    use lele_lint::EntryKind;
    use lele_lint::Project;

    #[test]
    fn test_usage() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("__keywords__")).unwrap();
        std::fs::write(
            root.path().join("__keywords__").join("r702_9b_flying.rs"),
            "pub struct Flying;\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        let files = VerdigrisLinter::keyword_files(&project);
        assert_eq!(files.len(), 1);
        assert_eq!(
            files[0].relative_path,
            std::path::PathBuf::from("__keywords__/r702_9b_flying.rs")
        );
        assert!(matches!(files[0].kind, EntryKind::File));
    }

    #[test]
    fn subdirectories_are_skipped() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("__keywords__").join("nested")).unwrap();
        std::fs::write(
            root.path().join("__keywords__").join("r702_9b_flying.rs"),
            "pub struct Flying;\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        let files = VerdigrisLinter::keyword_files(&project);
        assert_eq!(files.len(), 1);
    }

    #[test]
    fn missing_keywords_root_is_empty() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        let files = VerdigrisLinter::keyword_files(&project);
        assert_eq!(files.len(), 0);
    }

    #[test]
    fn keywords_dir_outside_the_crate_root_is_empty() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("elsewhere_keywords")).unwrap();
        std::fs::write(
            root.path().join("elsewhere_keywords").join("r702_9b_flying.rs"),
            "pub struct Flying;\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"elsewhere_keywords\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().join("crates").join("demo"),
            config_dir: root.path().to_path_buf(),
            ..Project::default()
        };
        std::fs::create_dir_all(&project.root).unwrap();
        let files = VerdigrisLinter::keyword_files(&project);
        assert_eq!(files.len(), 0);
    }

    #[test]
    fn nested_keywords_dir_is_used_by_full_path() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("outer").join("__keywords__")).unwrap();
        std::fs::write(
            root.path().join("outer").join("__keywords__").join("r702_9b_flying.rs"),
            "pub struct Flying;\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"outer/__keywords__\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        let files = VerdigrisLinter::keyword_files(&project);
        assert_eq!(files.len(), 1);
        assert_eq!(
            files[0].relative_path,
            std::path::PathBuf::from("outer/__keywords__/r702_9b_flying.rs")
        );
    }

    #[test]
    fn custom_keywords_dir_is_used() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("custom_keywords")).unwrap();
        std::fs::write(
            root.path().join("custom_keywords").join("r702_9b_flying.rs"),
            "pub struct Flying;\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"custom_keywords\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        let files = VerdigrisLinter::keyword_files(&project);
        assert_eq!(files.len(), 1);
        assert_eq!(
            files[0].relative_path,
            std::path::PathBuf::from("custom_keywords/r702_9b_flying.rs")
        );
    }

    #[test]
    fn files_come_back_sorted() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("__keywords__")).unwrap();
        for name in ["trample.rs", "flying.rs", "mod.rs"] {
            std::fs::write(root.path().join("__keywords__").join(name), "").unwrap();
        }
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        let files = VerdigrisLinter::keyword_files(&project);
        let names: Vec<String> = files
            .iter()
            .map(|file| {
                file.relative_path.file_name().unwrap_or_default().to_string_lossy().into_owned()
            })
            .collect();
        assert_eq!(names, ["flying.rs", "mod.rs", "trample.rs"]);
    }
}
